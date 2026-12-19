# RustMonitor

RustMonitor — A lightweight, native PC performance monitor designed for gamers, built entirely in Rust.

El objetivo es detectar qué aplicaciones compiten por recursos mientras juegas, con una vista legible en un segundo monitor. En Windows se abre una ventana nativa oscura y redimensionable. Puedes moverla al segundo monitor.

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
# Modo de consola alternativo
.\target\release\rust-monitor.exe --console
```

## Estado

El dashboard se adapta a una o dos columnas. Muestra modelo, uso global y frecuencia media de CPU, porcentaje y capacidad de RAM, modelo y capacidad dedicada de cada GPU, sensores disponibles y capacidad por volumen. Las barras indican el uso actual. La red se muestra por interfaz en unidades binarias por segundo para evitar sumar tráfico duplicado.

En Procesos, pulsa CPU o RAM para alternar entre los cinco mayores consumos. La CPU de cada proceso se expresa sobre la capacidad del equipo. En consola, el 100 % equivale a un procesador lógico. Pasa el cursor sobre un nombre truncado para leerlo completo. La VRAM ocupada por todo el sistema y la utilización global normalizada de GPU siguen pendientes.

La consola muestra cada segundo CPU global y por procesador lógico, frecuencias, RAM, capacidad de discos, tasas de red, cinco procesos por CPU, GPU por adaptador y sensores disponibles. El ranking tarda tres segundos en aparecer. N/D indica una lectura ausente o todavía en preparación.

Rust 2024 y Cargo con sysinfo 0.40.5. Los collectors leen el sistema, SystemMonitor conserva los datos en modelos y main selecciona la presentación. [Arquitectura y unidades](docs/ARCHITECTURE.md).

La interfaz usa eframe y egui 0.38. Las tarjetas de CPU global y RAM usan egui_plot 0.39 para mostrar hasta 60 muestras del último minuto entre 0 y 100 %. El extremo derecho corresponde a la última lectura. Los huecos indican datos ausentes o ciclos perdidos. El historial se descarta al cerrar. Los FPS y el overlay siguen [pendientes](docs/ROADMAP.md). Las metas experimentales de consumo e impacto en juegos se detallan en [Rendimiento](docs/PERFORMANCE.md) y se evaluarán con [pruebas comparativas](docs/BENCHMARKS.md).
