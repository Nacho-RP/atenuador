// atenuador — oscurece la pantalla con una capa negra semitransparente.
//
// Wayland nativo (KDE/KWin): superficie `wlr-layer-shell` en la capa Overlay, anclada a los
// cuatro bordes, con región de entrada vacía (los clics la atraviesan) y sin foco de teclado.
// El "dibujo" es un buffer de 1×1 píxel (`wp_single_pixel_buffer`) escalado a pantalla completa
// con `wp_viewporter`, así que no hay framebuffer: memoria prácticamente nula y cero GPU/CPU.
// El proceso permanece bloqueado en `poll()` hasta que llega un evento.

use std::{
    error::Error,
    io::{ErrorKind, Read, Write},
    os::unix::net::UnixStream,
    sync::{mpsc, Arc},
};

use ksni::{
    blocking::TrayMethods,
    menu::{CheckmarkItem, StandardItem},
    Icon, MenuItem, ToolTip,
};
use rustix::event::{poll, PollFd, PollFlags};
use wayland_client::{
    backend::WaylandError,
    delegate_noop,
    globals::{registry_queue_init, GlobalListContents},
    protocol::{
        wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_region::WlRegion,
        wl_registry::WlRegistry, wl_surface::WlSurface,
    },
    Connection, Dispatch, EventQueue, QueueHandle,
};
use wayland_protocols::wp::{
    single_pixel_buffer::v1::client::wp_single_pixel_buffer_manager_v1::WpSinglePixelBufferManagerV1,
    viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

const NIVELES: [u8; 6] = [30, 40, 50, 60, 70, 80];
const NIVEL_INICIAL: u8 = 30;

// ───────────────────────── Comunicación bandeja → bucle Wayland ─────────────────────────

enum Cmd {
    Alternar,
    Nivel(u8),
    Salir,
}

/// Envía comandos al hilo principal y lo despierta escribiendo un byte en un socket
/// que el bucle principal vigila con `poll()` junto al socket de Wayland.
struct Notificador {
    tx: mpsc::Sender<Cmd>,
    despertar: UnixStream,
}

impl Notificador {
    fn enviar(&self, cmd: Cmd) {
        if self.tx.send(cmd).is_ok() {
            let _ = (&self.despertar).write(&[1]);
        }
    }
}

// ───────────────────────────────────── Bandeja ──────────────────────────────────────────

struct Bandeja {
    nivel: u8,
    icono: Vec<u8>,
    notif: Arc<Notificador>,
}

impl ksni::Tray for Bandeja {
    fn id(&self) -> String {
        "atenuador".into()
    }

    fn title(&self) -> String {
        "Atenuador de pantalla".into()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "Atenuador de pantalla".into(),
            ..Default::default()
        }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![Icon {
            width: 64,
            height: 64,
            data: self.icono.clone(),
        }]
    }

    // Clic izquierdo: activar/desactivar la capa.
    fn activate(&mut self, _x: i32, _y: i32) {
        self.notif.enviar(Cmd::Alternar);
    }

    // Clic derecho: menú con los niveles y "Salir".
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items: Vec<MenuItem<Self>> = NIVELES
            .iter()
            .map(|&v| {
                CheckmarkItem {
                    label: format!("{v}%"),
                    checked: self.nivel == v,
                    activate: Box::new(move |this: &mut Self| {
                        this.nivel = v;
                        this.notif.enviar(Cmd::Nivel(v));
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Salir".into(),
                activate: Box::new(|this: &mut Self| this.notif.enviar(Cmd::Salir)),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}

/// Icono 64×64 ARGB32 (orden de red: A, R, G, B): un sol ámbar con ocho rayos.
fn icono_argb() -> Vec<u8> {
    const N: usize = 64;
    let c = (N as f32 - 1.0) / 2.0;
    let mut datos = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (px, py) = (x as f32 - c, y as f32 - c);
            // Disco central.
            let mut cob = (14.5 - (px * px + py * py).sqrt()).clamp(0.0, 1.0);
            // Rayos: segmentos entre r=21 y r=30, grosor ≈ 4 px.
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (dx, dy) = (a.cos(), a.sin());
                let t = (px * dx + py * dy).clamp(21.0, 30.0);
                let (qx, qy) = (px - dx * t, py - dy * t);
                let d = (qx * qx + qy * qy).sqrt();
                cob = cob.max((2.25 - d).clamp(0.0, 1.0));
            }
            datos.extend_from_slice(&[(cob * 255.0).round() as u8, 255, 200, 50]);
        }
    }
    datos
}

// ─────────────────────────────────── Estado Wayland ─────────────────────────────────────

struct Capa {
    superficie: WlSurface,
    capa: ZwlrLayerSurfaceV1,
    viewport: WpViewport,
    buffer: Option<WlBuffer>,
    /// Tamaño lógico recibido en el primer `configure`; `None` hasta entonces.
    tamano: Option<(i32, i32)>,
}

struct Estado {
    qh: QueueHandle<Estado>,
    compositor: WlCompositor,
    layer_shell: ZwlrLayerShellV1,
    viewporter: WpViewporter,
    pixel: WpSinglePixelBufferManagerV1,
    porcentaje: u8,
    /// `Some` ⇔ la atenuación está activa (superficie creada y mapeada).
    capa: Option<Capa>,
}

impl Estado {
    fn alternar(&mut self) {
        if self.capa.is_some() {
            self.ocultar();
        } else {
            self.mostrar();
        }
    }

    fn mostrar(&mut self) {
        let qh = &self.qh;
        let superficie = self.compositor.create_surface(qh, ());
        let capa = self.layer_shell.get_layer_surface(
            &superficie,
            None, // la elige el compositor
            Layer::Overlay,
            "atenuador".into(),
            qh,
            (),
        );
        capa.set_anchor(Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right);
        capa.set_size(0, 0); // 0 = ocupar todo el espacio anclado
        capa.set_exclusive_zone(-1); // ignora paneles: cubre toda la pantalla
        capa.set_keyboard_interactivity(KeyboardInteractivity::None); // no roba el foco

        // Región de entrada vacía → los clics atraviesan la capa.
        let region: WlRegion = self.compositor.create_region(qh, ());
        superficie.set_input_region(Some(&region));
        region.destroy();

        let viewport = self.viewporter.get_viewport(&superficie, qh, ());

        // Commit inicial sin buffer; el compositor responde con `configure`.
        superficie.commit();

        self.capa = Some(Capa {
            superficie,
            capa,
            viewport,
            buffer: None,
            tamano: None,
        });
    }

    fn ocultar(&mut self) {
        if let Some(c) = self.capa.take() {
            // El rol (layer surface) debe destruirse antes que el wl_surface.
            c.viewport.destroy();
            c.capa.destroy();
            c.superficie.destroy();
            if let Some(b) = c.buffer {
                b.destroy();
            }
        }
    }

    fn fijar_nivel(&mut self, porcentaje: u8) {
        self.porcentaje = porcentaje;
        self.dibujar();
    }

    fn al_configurar(&mut self, ancho: u32, alto: u32) {
        if ancho == 0 || alto == 0 {
            return;
        }
        if let Some(c) = self.capa.as_mut() {
            c.tamano = Some((ancho as i32, alto as i32));
        }
        self.dibujar();
    }

    /// Negro con alfa = porcentaje (alfa premultiplicado; el negro no cambia al premultiplicar).
    fn dibujar(&mut self) {
        let alfa = (self.porcentaje as u64 * u32::MAX as u64 / 100) as u32;
        let Some(c) = self.capa.as_mut() else { return };
        let Some((w, h)) = c.tamano else { return };

        let buffer = self
            .pixel
            .create_u32_rgba_buffer(0, 0, 0, alfa, &self.qh, ());
        c.superficie.attach(Some(&buffer), 0, 0);
        c.superficie.damage_buffer(0, 0, 1, 1);
        c.viewport.set_destination(w, h);
        c.superficie.commit();

        if let Some(anterior) = c.buffer.replace(buffer) {
            anterior.destroy();
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for Estado {
    fn event(
        estado: &mut Self,
        capa: &ZwlrLayerSurfaceV1,
        evento: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match evento {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                capa.ack_configure(serial);
                estado.al_configurar(width, height);
            }
            // El compositor cierra la capa (p. ej. al desconectar el monitor): queda inactiva.
            zwlr_layer_surface_v1::Event::Closed => estado.ocultar(),
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Estado {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Estado: WlCompositor);
delegate_noop!(Estado: WlRegion);
delegate_noop!(Estado: ZwlrLayerShellV1);
delegate_noop!(Estado: WpViewporter);
delegate_noop!(Estado: WpViewport);
delegate_noop!(Estado: WpSinglePixelBufferManagerV1);
delegate_noop!(Estado: ignore WlSurface);
delegate_noop!(Estado: ignore WlBuffer);

// ───────────────────────────────────── Bucle principal ──────────────────────────────────

fn vaciar_cola(cola: &EventQueue<Estado>) -> Result<(), Box<dyn Error>> {
    match cola.flush() {
        Ok(()) => Ok(()),
        Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn ejecutar() -> Result<(), Box<dyn Error>> {
    let conn = Connection::connect_to_env()
        .map_err(|e| format!("no se pudo conectar con el servidor Wayland: {e}"))?;
    let (globales, mut cola) = registry_queue_init::<Estado>(&conn)?;
    let qh = cola.handle();

    let compositor: WlCompositor = globales
        .bind(&qh, 4..=4, ())
        .map_err(|e| format!("wl_compositor no disponible: {e}"))?;
    let layer_shell: ZwlrLayerShellV1 = globales
        .bind(&qh, 1..=1, ())
        .map_err(|e| format!("el compositor no ofrece wlr-layer-shell: {e}"))?;
    let viewporter: WpViewporter = globales
        .bind(&qh, 1..=1, ())
        .map_err(|e| format!("el compositor no ofrece wp_viewporter: {e}"))?;
    let pixel: WpSinglePixelBufferManagerV1 = globales
        .bind(&qh, 1..=1, ())
        .map_err(|e| format!("el compositor no ofrece wp_single_pixel_buffer: {e}"))?;

    let mut estado = Estado {
        qh,
        compositor,
        layer_shell,
        viewporter,
        pixel,
        porcentaje: NIVEL_INICIAL,
        capa: None,
    };

    // Canal + "pipe" de despertar para los comandos que llegan desde el hilo de la bandeja.
    let (despertar_rx, despertar_tx) = UnixStream::pair()?;
    despertar_rx.set_nonblocking(true)?;
    despertar_tx.set_nonblocking(true)?;
    let (tx, rx) = mpsc::channel();
    let notif = Arc::new(Notificador {
        tx,
        despertar: despertar_tx,
    });

    let bandeja = Bandeja {
        nivel: NIVEL_INICIAL,
        icono: icono_argb(),
        notif,
    }
    .spawn()
    .map_err(|e| format!("no se pudo crear el icono de bandeja: {e}"))?;

    'principal: loop {
        // 1) Vaciar primero el aviso y luego los comandos (así no se pierde ninguno).
        let mut basura = [0u8; 64];
        while matches!((&despertar_rx).read(&mut basura), Ok(n) if n > 0) {}
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                Cmd::Alternar => estado.alternar(),
                Cmd::Nivel(v) => estado.fijar_nivel(v),
                Cmd::Salir => break 'principal,
            }
        }

        // 2) Procesar eventos de Wayland ya leídos y enviar nuestras peticiones.
        cola.dispatch_pending(&mut estado)?;
        vaciar_cola(&cola)?;

        // 3) Dormir hasta que haya datos de Wayland o un comando de la bandeja.
        let Some(guardia) = cola.prepare_read() else {
            continue; // quedaron eventos pendientes por despachar
        };
        let wayland_listo = {
            let fd_wayland = guardia.connection_fd();
            let mut fds = [
                PollFd::new(&fd_wayland, PollFlags::IN),
                PollFd::new(&despertar_rx, PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Ok(_) => !fds[0].revents().is_empty(),
                Err(rustix::io::Errno::INTR) => false,
                Err(e) => return Err(e.into()),
            }
        };
        if wayland_listo {
            match guardia.read() {
                Ok(_) => {}
                Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        } // si no, `guardia` se descarta y cancela la lectura
    }

    estado.ocultar();
    let _ = vaciar_cola(&cola);
    bandeja.shutdown().wait();
    Ok(())
}

fn main() {
    if let Err(e) = ejecutar() {
        eprintln!("atenuador: {e}");
        std::process::exit(1);
    }
}
