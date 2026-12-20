# RustMonitor

Proyecto educativo nativo de Windows en Rust 2024 y Cargo para crear un monitor de hardware gaming minimalista y de bajo consumo que permanezca abierto en una segunda pantalla. Comunícate en español. Explica brevemente cada decisión relevante y enseña ownership, préstamos y manejo de errores con ejemplos del cambio. Prefiere pasos pequeños y verificables.

## Estado y arquitectura

- src/main.rs abre la interfaz por defecto o imprime cada segundo con --console. Conserva CPU en porcentaje y RAM en GiB salvo petición expresa.
- src/collectors/ contiene CPU global y lógica, información estática y frecuencias, RAM, capacidad de discos, red en B/s, procesos por CPU, GPU por adaptador y temperaturas disponibles. Evita imprimir desde los collectors.
- En Windows sysinfo suma motores y la memoria gráfica local usada corresponde al proceso. Para uso y VRAM globales en NVIDIA usa NVML por dirección PCI. Respeta N/D cuando falten datos. Consulta [arquitectura e intervalos](docs/ARCHITECTURE.md).
- src/models/ contiene los datos compartidos. src/services/ coordina plazos y conserva la última muestra con SystemMonitor.
- src/ui/ contiene la aplicación eframe, el dashboard egui, theme.rs y process_table.rs. Conserva Snapshot, el buzón de una muestra y el hilo de recolección. Normaliza la CPU de procesos al equipo en la vista gráfica. Reserva src/utils/ para utilidades compartidas, tests/ para integración y assets/ para recursos. Crea módulos solo cuando sean necesarios y deja las carpetas vacías sin relleno.

## Desarrollo

- Revisa `git status --short --branch` antes de editar. Conserva cambios locales. Trabaja en develop sin cambiar de rama automáticamente. Evita modificar main, hacer commits o push sin solicitud expresa.
- Limita cada cambio a la etapa pedida. Revisa Cargo.toml y la documentación de las versiones instaladas. Evita actualizar o agregar dependencias sin justificación. Mantén Rust nativo sin tecnologías web, backend ni bases de datos.
- Prefiere préstamos y tipos simples. Usa Option para ausencias y Result para fallos. Evita clones, unsafe injustificado y abstracciones prematuras.
- Sigue las [metas de bajo consumo](docs/PERFORMANCE.md). Reutiliza buffers e instancias, actualiza solo datos necesarios, acota históricos y evita esperas activas, escrituras continuas, privilegios elevados, procesos externos e inyección en juegos.
- Separa muestreo y renderizado. Evita bloquear el hilo gráfico y repinta bajo demanda.

## Verificación obligatoria

Antes y después de cambios en Rust, ejecuta `cargo fmt --check`, `cargo check`, `cargo clippy`, `cargo test` y `cargo build --release`. Conserva pruebas y cubre lógica nueva con muestras controladas o relaciones como RAM usada menor o igual a total. Para cambios de consola ejecuta `cargo run -- --console`, observa dos muestras consecutivas como mínimo y detén el proceso. Para cambios de interfaz, verifica apertura, métricas, redimensionamiento y cierre del proceso con `cargo run`. Informa resultados, advertencias, fallos y verificaciones pendientes. Evita afirmar mejoras sin mediciones.

## Roadmap

Dashboard, muestreo independiente y gráficos implementados. Conserva hasta 60 muestras en 60 segundos por serie de CPU global, RAM y uso de GPU por dirección PCI en models/history.rs y presta los puntos a egui_plot desde ui/charts.rs.

- Conserva la implementación de develop y reutiliza collectors, models, services y UI. Trabaja en una etapa por vez y mantén actualizado el [estado de las 15 etapas](docs/ROADMAP.md).
- Prioriza cuatro secciones compactas, oscuras y adaptables según el [alcance del dashboard](README.md#dashboard-previsto). CPU y GPU incluyen históricos acotados de uso y temperatura. RAM incluye memoria disponible. Conserva el Top 5 por RAM descendente como vista inicial, las barras relativas al máximo y el selector de CPU por proceso. Agrupa solo procesos emparentados con la misma ruta absoluta y tiempos de inicio compatibles.
- Usa SystemMonitor::for_dashboard() en la ventana. Conserva red por interfaz y discos por volumen solo en consola con SystemMonitor::new(). Aplaza FPS, overlay y alertas.
- Investiga más adelante las APIs para AMD Ryzen 7 7800X3D. Valida cada lectura antes de mostrarla. Usa N/D si falta una fuente fiable.
- Mantén las metas de consumo en cada etapa y posterga los benchmarks exhaustivos hasta completar las funciones principales.
