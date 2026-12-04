# atenuador

Atenuador de pantalla para Linux y Wayland, controlado desde la bandeja del
sistema. Superpone una capa negra semitransparente que deja pasar los clics y
permite elegir una opacidad del 30 al 80 %.

## Requisitos

- Un compositor Wayland que ofrezca `wlr-layer-shell`, `wp_viewporter` y
  `wp_single_pixel_buffer`, además de `wl_compositor` versión 4. Está pensado
  para KDE Plasma/KWin; la disponibilidad de los protocolos depende del compositor.
- Una bandeja compatible con StatusNotifierItem y un bus D-Bus de sesión.
- Rust y Cargo actuales. Las dependencias de `Cargo.lock` declaran requisitos
  de hasta Rust 1.89; la compilación se comprueba con Rust 1.100.
- Un compilador C, `pkg-config` y la biblioteca de desarrollo de Wayland
  (`wayland` en Arch Linux o `libwayland-dev` en Debian/Ubuntu).

## Compilar e instalar

```sh
cargo build --release --locked
install -d "$HOME/.local/bin"
install -m 755 target/release/atenuador "$HOME/.local/bin/atenuador"
```

También se incluye `./install.sh`, que compila en modo release e instala en
`~/.local/bin`. Se puede elegir otro destino con `DEST_DIR=/ruta ./install.sh`.
El directorio elegido debe estar en `PATH`.

## Uso

Ejecuta `atenuador` dentro de tu sesión Wayland:

- Clic izquierdo en el icono: activar o desactivar la capa.
- Menú contextual: elegir 30, 40, 50, 60, 70 u 80 %, o salir.
- Al arrancar, la capa está desactivada y el nivel seleccionado es 30 %.

Para iniciarlo con Plasma, añade el ejecutable en la configuración de
autoarranque de la sesión.

## Funcionamiento y límites

La superficie usa la capa `Overlay`, una región de entrada vacía y ningún foco
de teclado. Se dibuja un píxel negro con alfa y se escala mediante
`wp_viewporter`. El bucle espera eventos de Wayland y de la bandeja con `poll()`.

La atenuación es visual: no cambia la retroiluminación del monitor ni garantiza
un ahorro de energía. Se crea una sola superficie en la salida que elija el
compositor; no se implementa cobertura de todos los monitores. No hay soporte
X11 en esta versión.

El código no implementa conexiones a Internet, telemetría ni almacenamiento de
configuración. El icono se genera en memoria; no se incluyen imágenes externas.

## Licencia

La licencia del código propio está pendiente de elección. El proyecto todavía
no concede una licencia de código abierto. Las dependencias conservan sus
licencias; el inventario está en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
