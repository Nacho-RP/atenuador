# Dependencias y licencias de terceros

Inventario revisado el 4 de diciembre de 2026 a partir de `Cargo.lock` y de
`cargo metadata --locked`. Incluye dependencias transitivas y de otras
plataformas; no todas se compilan en Linux. Los paquetes se obtienen de crates.io
y no se incluyen como código fuente ni como binarios en este repositorio.

## Código propio

El proyecto no tiene una licencia elegida para su código propio. Este inventario
no concede derechos sobre ese código ni cambia las licencias de terceros.

## Dependencias Rust

Se reproduce la declaración de licencia de cada versión publicada. `OR` indica
alternativas; las barras `/` son la notación antigua para alternativas usada por
algunos paquetes. `AND` exige cumplir ambas licencias indicadas.

| Paquete | Versión | Licencia declarada |
| --- | --- | --- |
| [arc-swap](https://crates.io/crates/arc-swap/1.9.3) | 1.9.3 | MIT OR Apache-2.0 |
| [async-broadcast](https://crates.io/crates/async-broadcast/0.7.2) | 0.7.2 | MIT OR Apache-2.0 |
| [async-channel](https://crates.io/crates/async-channel/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [async-executor](https://crates.io/crates/async-executor/1.14.0) | 1.14.0 | Apache-2.0 OR MIT |
| [async-io](https://crates.io/crates/async-io/2.6.0) | 2.6.0 | Apache-2.0 OR MIT |
| [async-lock](https://crates.io/crates/async-lock/3.4.2) | 3.4.2 | Apache-2.0 OR MIT |
| [async-process](https://crates.io/crates/async-process/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [async-recursion](https://crates.io/crates/async-recursion/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [async-signal](https://crates.io/crates/async-signal/0.2.14) | 0.2.14 | Apache-2.0 OR MIT |
| [async-task](https://crates.io/crates/async-task/4.7.1) | 4.7.1 | Apache-2.0 OR MIT |
| [async-trait](https://crates.io/crates/async-trait/0.1.92) | 0.1.92 | MIT OR Apache-2.0 |
| [atomic-waker](https://crates.io/crates/atomic-waker/1.1.2) | 1.1.2 | Apache-2.0 OR MIT |
| [autocfg](https://crates.io/crates/autocfg/1.5.1) | 1.5.1 | Apache-2.0 OR MIT |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 |
| [blocking](https://crates.io/crates/blocking/1.7.0) | 1.7.0 | Apache-2.0 OR MIT |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.3) | 3.20.3 | MIT OR Apache-2.0 |
| [cc](https://crates.io/crates/cc/1.9.0) | 1.9.0 | MIT OR Apache-2.0 |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 |
| [concurrent-queue](https://crates.io/crates/concurrent-queue/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [crossbeam-queue](https://crates.io/crates/crossbeam-queue/0.3.14) | 0.3.14 | MIT OR Apache-2.0 |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 |
| [downcast-rs](https://crates.io/crates/downcast-rs/1.2.1) | 1.2.1 | MIT/Apache-2.0 |
| [endi](https://crates.io/crates/endi/1.1.1) | 1.1.1 | MIT |
| [enumflags2](https://crates.io/crates/enumflags2/0.7.12) | 0.7.12 | MIT OR Apache-2.0 |
| [enumflags2_derive](https://crates.io/crates/enumflags2_derive/0.7.12) | 0.7.12 | MIT OR Apache-2.0 |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT |
| [errno](https://crates.io/crates/errno/0.3.14) | 0.3.14 | MIT OR Apache-2.0 |
| [event-listener](https://crates.io/crates/event-listener/5.4.2) | 5.4.2 | Apache-2.0 OR MIT |
| [event-listener-strategy](https://crates.io/crates/event-listener-strategy/0.5.4) | 0.5.4 | Apache-2.0 OR MIT |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.15) | 0.1.15 | MIT OR Apache-2.0 |
| [futures-channel](https://crates.io/crates/futures-channel/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-io](https://crates.io/crates/futures-io/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-lite](https://crates.io/crates/futures-lite/2.6.1) | 2.6.1 | Apache-2.0 OR MIT |
| [futures-macro](https://crates.io/crates/futures-macro/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.4.3) | 0.4.3 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.1) | 0.17.1 | MIT OR Apache-2.0 |
| [hermit-abi](https://crates.io/crates/hermit-abi/0.5.3) | 0.5.3 | MIT OR Apache-2.0 |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | MIT OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap/2.14.2) | 2.14.2 | Apache-2.0 OR MIT |
| [js-sys](https://crates.io/crates/js-sys/0.3.106) | 0.3.106 | MIT OR Apache-2.0 |
| [ksni](https://crates.io/crates/ksni/0.3.7) | 0.3.7 | Unlicense |
| [libc](https://crates.io/crates/libc/0.2.191) | 0.2.191 | MIT OR Apache-2.0 |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | Unlicense OR MIT |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | MIT |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 |
| [ordered-stream](https://crates.io/crates/ordered-stream/0.2.0) | 0.2.0 | MIT OR Apache-2.0 |
| [parking](https://crates.io/crates/parking/2.2.1) | 2.2.1 | Apache-2.0 OR MIT |
| [pastey](https://crates.io/crates/pastey/0.2.3) | 0.2.3 | MIT OR Apache-2.0 |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.17) | 0.2.17 | Apache-2.0 OR MIT |
| [piper](https://crates.io/crates/piper/0.2.5) | 0.2.5 | MIT OR Apache-2.0 |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [polling](https://crates.io/crates/polling/3.11.0) | 3.11.0 | Apache-2.0 OR MIT |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 |
| [quick-xml](https://crates.io/crates/quick-xml/0.41.0) | 0.41.0 | MIT |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [r-efi](https://crates.io/crates/r-efi/6.0.0) | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [rustix](https://crates.io/crates/rustix/1.1.5) | 1.1.5 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_repr](https://crates.io/crates/serde_repr/0.1.21) | 0.1.21 | MIT OR Apache-2.0 |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 |
| [signal-hook-registry](https://crates.io/crates/signal-hook-registry/1.4.8) | 1.4.8 | MIT OR Apache-2.0 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT |
| [smallvec](https://crates.io/crates/smallvec/1.16.3) | 1.16.3 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.9) | 3.0.9 | MIT OR Apache-2.0 |
| [task-local](https://crates.io/crates/task-local/0.1.1) | 0.1.1 | MIT OR Apache-2.0 |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.2+spec-1.1.0) | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.17+spec-1.1.0) | 0.25.17+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.5+spec-1.1.0) | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing/0.1.44) | 0.1.44 | MIT |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.31) | 0.1.31 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.36) | 0.1.36 | MIT |
| [uds_windows](https://crates.io/crates/uds_windows/1.2.1) | 1.2.1 | MIT |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [uuid](https://crates.io/crates/uuid/1.28.0) | 1.28.0 | Apache-2.0 OR MIT |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.129) | 0.2.129 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.129) | 0.2.129 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.129) | 0.2.129 | MIT OR Apache-2.0 |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.129) | 0.2.129 | MIT OR Apache-2.0 |
| [wayland-backend](https://crates.io/crates/wayland-backend/0.3.17) | 0.3.17 | MIT |
| [wayland-client](https://crates.io/crates/wayland-client/0.31.15) | 0.31.15 | MIT |
| [wayland-protocols](https://crates.io/crates/wayland-protocols/0.32.13) | 0.32.13 | MIT |
| [wayland-protocols-wlr](https://crates.io/crates/wayland-protocols-wlr/0.3.12) | 0.3.12 | MIT |
| [wayland-scanner](https://crates.io/crates/wayland-scanner/0.31.11) | 0.31.11 | MIT |
| [wayland-sys](https://crates.io/crates/wayland-sys/0.31.11) | 0.31.11 | MIT |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [winnow](https://crates.io/crates/winnow/1.0.4) | 1.0.4 | MIT |
| [zbus](https://crates.io/crates/zbus/5.19.0) | 5.19.0 | MIT |
| [zbus_macros](https://crates.io/crates/zbus_macros/5.19.0) | 5.19.0 | MIT |
| [zbus_names](https://crates.io/crates/zbus_names/4.3.5) | 4.3.5 | MIT |
| [zcheapstr](https://crates.io/crates/zcheapstr/1.1.0) | 1.1.0 | MIT |
| [zvariant](https://crates.io/crates/zvariant/5.15.1) | 5.15.1 | MIT |
| [zvariant_derive](https://crates.io/crates/zvariant_derive/5.15.1) | 5.15.1 | MIT |
| [zvariant_utils](https://crates.io/crates/zvariant_utils/4.2.0) | 4.2.0 | MIT |

## Bibliotecas y recursos del sistema

La biblioteca Wayland instalada declara una licencia de tipo MIT/Expat. Se
enlaza con la biblioteca del sistema. El icono de la aplicación se dibuja
mediante código; no se incluyen iconos, fuentes ni fotografías de terceros.

`r-efi` ofrece MIT, Apache-2.0 o LGPL-2.1-or-later como alternativas; su presencia
en el archivo de bloqueo no obliga por sí sola a elegir LGPL. `unicode-ident`
declara además Unicode-3.0, cuyos avisos deben conservarse al redistribuir.

## Redistribución

No se han detectado dependencias Rust sin declaración de licencia. Este
inventario es una revisión de las declaraciones de los paquetes, no una
certificación de autoría. Antes de publicar binarios o incorporar fuentes de
terceros, deben reunirse los textos, atribuciones y avisos aplicables a la
configuración distribuida, incluidas las condiciones adicionales de Unicode.
Mantener el repositorio privado no sustituye al cumplimiento de esas licencias.
