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

La ventana muestra CPU global, RAM usada y total en GiB, modelo de cada GPU y capacidad dedicada total. Las barras indican el uso actual. La VRAM ocupada por todo el sistema y la utilización global normalizada de GPU siguen pendientes.

La consola muestra cada segundo CPU global y por procesador lógico, frecuencias, RAM, capacidad de discos, tasas de red, cinco procesos por CPU, GPU por adaptador y sensores disponibles. El ranking tarda tres segundos en aparecer. N/D indica una lectura ausente o todavía en preparación.

Rust 2024 y Cargo con sysinfo 0.40.5. Los collectors leen el sistema, SystemMonitor conserva los datos en modelos y main selecciona la presentación. [Arquitectura y unidades](docs/ARCHITECTURE.md).

La interfaz usa eframe y egui 0.38. Los gráficos con egui_plot 0.39, los FPS y el overlay siguen [pendientes](docs/ROADMAP.md). Las metas experimentales de consumo e impacto en juegos se detallan en [Rendimiento](docs/PERFORMANCE.md) y se evaluarán con [pruebas comparativas](docs/BENCHMARKS.md).
