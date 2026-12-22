# RustMonitor

RustMonitor es un monitor de hardware gaming nativo de Windows, escrito en Rust. Está diseñado para permanecer abierto en un segundo monitor mientras juegas. El objetivo es poder consultar el uso de CPU, GPU y RAM de un vistazo con un consumo reducido.

## Dashboard previsto

La vista principal reúne cuatro secciones. La disponibilidad de cada dato depende del hardware y de las fuentes implementadas.

| Sección | Información prevista |
|---|---|
| CPU | Modelo, uso global y por núcleo, temperatura, frecuencia actual y máxima, núcleos físicos, procesadores lógicos y consumo energético cuando esté disponible. Gráficos de uso global y temperatura. |
| GPU | Modelo, utilización global validada por adaptador, temperatura, frecuencia, consumo energético, velocidad de ventiladores cuando esté disponible y VRAM utilizada y total. Gráficos de uso y temperatura. |
| RAM | Porcentaje utilizado, memoria usada, disponible y total en GiB y gráfico de utilización. |
| Top 5 aplicaciones por RAM | Nombre, memoria y barra de consumo en orden descendente. Solo se agruparán procesos si se puede identificar la aplicación de forma fiable. En caso de duda se mostrarán por separado. |

La ventana oculta las métricas sin lectura y los gráficos sin puntos. Una sola curva ocupa todo el ancho. El muestreo seguirá en segundo plano, con historiales limitados y renderizado bajo demanda.

## Puesta en marcha

Instala Git, Rust estable mediante [rustup](https://rustup.rs/) con el destino MSVC y las herramientas de compilación de Visual Studio con C++ de escritorio y Windows SDK. Para una copia nueva, ejecuta en PowerShell

```powershell
git clone --branch develop https://github.com/MatiasAlarconArias/proyecto-RustMonitor.git
cd proyecto-RustMonitor
cargo run --locked
```

En una copia existente, ejecuta el último comando desde la raíz. Cierra la ventana para detener el muestreo. Para usar la consola ejecuta `cargo run --locked -- --console` y detén el proceso con Ctrl+C. Para compilar y ejecutar la versión optimizada de Windows usa

```powershell
cargo build --release --locked
.\target\release\rust-monitor.exe
# El doble clic abre solo el dashboard. Para ver las métricas en esta terminal
.\target\release\rust-monitor.exe --console | Out-Host
```

## Estado actual

El dashboard se adapta a una o dos columnas. Muestra modelo, uso global y frecuencia media de CPU, porcentaje de RAM y memoria usada, disponible y total, modelo y capacidad dedicada de cada GPU y sensores disponibles. Las barras indican el uso actual. La ventana no inicializa ni consulta los collectors de red y discos. Ambos siguen disponibles en consola.

El Top 5 por RAM muestra cada tres segundos las aplicaciones que más RAM consumen. El número entre paréntesis indica cuántos procesos se agruparon. Cada barra compara el consumo con el de la primera fila. El porcentaje se calcula respecto de la RAM total. Solo se suman procesos relacionados por parentesco con la misma ruta absoluta del ejecutable y tiempos de inicio compatibles. Las instancias independientes pueden aparecer por separado. Pulsa CPU para ver los cinco procesos con mayor uso de procesador y RAM para volver al ranking de aplicaciones. La CPU de cada proceso se expresa sobre la capacidad del equipo. En consola, el 100 % equivale a un procesador lógico. Pasa el cursor sobre un nombre truncado para leerlo completo.

En tarjetas NVIDIA compatibles, el dashboard consulta NVML cada segundo para mostrar uso de GPU, temperatura, frecuencias gráfica y de memoria, potencia, velocidad del primer ventilador y VRAM usada y total. Cada dato depende del controlador. Si falta NVML o una consulta falla, se ocultan las métricas afectadas. La consola conserva la suma de motores y la memoria local del proceso.

La consola muestra cada segundo CPU global y por procesador lógico, frecuencias, RAM, capacidad de discos, tasas de red, cinco procesos por CPU, GPU por adaptador y sensores disponibles. El ranking tarda tres segundos en aparecer. N/D indica una lectura ausente o todavía en preparación.

Rust 2024 y Cargo con sysinfo 0.40.5. Los collectors leen el sistema, SystemMonitor conserva los datos en modelos y main selecciona la presentación. [Arquitectura y unidades](docs/ARCHITECTURE.md).

La interfaz usa eframe y egui 0.38. Las secciones de CPU global, RAM y GPU usan egui_plot 0.39 para mostrar hasta 60 muestras del último minuto entre 0 y 100 %. Cada GPU tiene su propia curva de uso, visible cuando hay al menos una lectura válida. El extremo derecho corresponde a la última lectura. Los huecos indican datos ausentes o ciclos perdidos. Las curvas de temperatura de CPU y GPU usan °C y requieren un sensor identificable. El historial se descarta al cerrar.

## Próximos pasos

La [hoja de ruta](docs/ROADMAP.md) prioriza completar la información de CPU. Más adelante se investigarán las APIs compatibles con AMD Ryzen 7 7800X3D. FPS, overlay y alertas quedan aplazados.

Las [metas de consumo e impacto en juegos](docs/PERFORMANCE.md) guían el desarrollo. Las [pruebas comparativas exhaustivas](docs/BENCHMARKS.md) se realizarán al completar las funciones principales.
