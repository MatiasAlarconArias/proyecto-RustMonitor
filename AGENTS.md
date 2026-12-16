# RustMonitor

RustMonitor es un proyecto educativo de monitoreo de recursos en tiempo real
para Windows. Usa Rust 2024 y Cargo. Comunícate en español y explica brevemente
las decisiones técnicas que ayuden a entender el código.

## Estado actual

`src/main.rs` usa `sysinfo` para mostrar en consola el uso global de CPU en
porcentaje y la RAM usada y total en GiB cada segundo. Conserva estas unidades
y la frecuencia de actualización salvo que la tarea solicite cambiarlas.

## Organización prevista

La modularización será progresiva. Crea módulos solo cuando la tarea los
necesite. Mantén las carpetas vacías sin archivos de relleno.

- `src/collectors/` obtiene métricas con `sysinfo` o las API de Windows.
- `src/models/` define los datos que comparten los módulos.
- `src/services/` coordina la recolección y la lógica de aplicación.
- `src/ui/` presenta las métricas con `eframe`, `egui` y `egui_plot`.
- `src/utils/` reúne funciones reutilizables, como conversiones de unidades.
- `tests/` contiene pruebas de integración.
- `assets/` contiene iconos, imágenes y otros recursos estáticos.

## Criterios de trabajo

- Revisa `git status --short --branch` antes de editar y conserva los cambios
  locales del usuario. Evita cambios de rama y commits sin solicitud expresa.
- Limita cada cambio a la etapa solicitada. Revisa `Cargo.toml` antes de
  incorporar dependencias para aprovechar las que ya están disponibles.
- Al implementar la interfaz, evita esperas bloqueantes en el hilo gráfico.
  Separa la frecuencia de muestreo de la frecuencia de renderizado.
- Para probar métricas variables, usa muestras controladas o comprueba rangos
  y relaciones, como RAM usada menor o igual a RAM total.

## Verificación

Para cambios en Rust, ejecuta `cargo fmt --check`, `cargo check` y `cargo test`.
Si cambias el monitoreo en consola, usa `cargo run` para observar al menos
dos muestras y detén el proceso. Informa qué verificaste y cualquier fallo
o comprobación pendiente.
