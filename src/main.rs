#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod collectors;
mod models;
mod services;
mod ui;

use models::metrics::SystemMetrics;
use services::monitor::SystemMonitor;
use std::thread;
use std::time::Instant;

fn main() -> eframe::Result {
    if std::env::args_os().skip(1).any(|arg| arg == "--console") {
        run_console();
    }
    ui::run()
}

fn run_console() -> ! {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AllocConsole, AttachConsole};

        // Conserva la salida heredada si se redirigió a un archivo o una tubería.
        if std::io::stdout().as_raw_handle().is_null() {
            // SAFETY: antes de crear hilos, usamos el identificador reservado del padre.
            unsafe { AttachConsole(ATTACH_PARENT_PROCESS).or_else(|_| AllocConsole()) }
                .expect("No se pudo abrir la consola de RustMonitor");
        }
    }
    let mut monitor = SystemMonitor::new().expect("Error al inicializar RustMonitor");
    let info = &monitor.info;
    println!("========== RUSTMONITOR ==========");
    println!("Procesador: {}", info.brand.as_deref().unwrap_or("N/D"));
    println!("Fabricante: {}", info.vendor.as_deref().unwrap_or("N/D"));
    println!("Arquitectura: {}", info.architecture);
    println!(
        "Núcleos físicos: {}",
        info.physical_cores
            .map_or_else(|| "N/D".into(), |n| n.to_string())
    );
    println!("Procesadores lógicos: {}", info.logical_cores);

    loop {
        thread::sleep(
            monitor
                .next_update()
                .saturating_duration_since(Instant::now()),
        );
        print_metrics(monitor.update());
    }
}

fn print_metrics(sample: &SystemMetrics) {
    println!("\n========== RENDIMIENTO ==========");
    println!("Uso global: {:.2}%", sample.cpu.usage_percent);
    for (index, usage) in sample.cpu.logical_percent.iter().enumerate() {
        println!("CPU {index}: {usage:.2}%");
    }
    for (index, mhz) in sample.cpu.frequencies_mhz.iter().enumerate() {
        println!("Frecuencia CPU {index}: {mhz} MHz");
    }
    println!(
        "RAM: {:.2} / {:.2} GiB",
        sample.memory.used_gib, sample.memory.total_gib
    );
    if sample.disks.is_empty() {
        println!("Discos: N/D");
    }
    for d in sample.disks.iter() {
        println!(
            "Disco {} (ocupado / total): {:.2} / {:.2} GiB",
            d.mount.display(),
            d.used_gib,
            d.total_gib
        );
    }
    if sample.networks.is_empty() {
        println!("Red: N/D");
    }
    for n in &sample.networks {
        println!(
            "Red {}: {:.0} B/s recibidos, {:.0} B/s enviados",
            n.interface, n.received_bytes_per_sec, n.transmitted_bytes_per_sec
        );
    }
    if sample.top_cpu.is_empty() {
        println!("Procesos: N/D");
    }
    for p in sample.top_cpu.iter() {
        println!(
            "PID {} {}: {:.2}% CPU (100% por procesador lógico), {:.2} GiB RAM",
            p.pid, p.name, p.cpu_percent, p.memory_gib
        );
    }
    if sample.gpus.is_empty() {
        println!("GPU: N/D");
    }
    for g in &sample.gpus {
        println!(
            "GPU {}: motores (suma) {}, memoria local de RustMonitor: {}, VRAM dedicada total: {}",
            g.model.as_deref().unwrap_or("N/D"),
            g.engine_sum_percent
                .map_or_else(|| "N/D".into(), |v| format!("{v:.2}%")),
            format_gib(g.monitor_local_gib),
            format_gib(g.dedicated_gib)
        );
    }
    if sample.temperatures_c.is_empty() {
        println!("Temperatura: N/D");
    }
    for (label, value) in sample.temperatures_c.iter() {
        println!("{label}: {value:.1} °C");
    }
}

fn format_gib(value: Option<f64>) -> String {
    value.map_or_else(|| "N/D".into(), |v| format!("{v:.2} GiB"))
}
