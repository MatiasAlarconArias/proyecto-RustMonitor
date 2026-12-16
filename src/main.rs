mod collectors;

use collectors::{cpu, disk, gpu, memory, network, process, temperature};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Gpus, Networks, System};

fn main() {
    let mut system = System::new().expect("Error al inicializar RustMonitor");

    // Primera actualización.
    cpu::refresh(&mut system);
    let mut disks = Disks::new().ok();
    let mut components = Components::new().ok();
    let mut gpus = Gpus::new_with_refreshed_list().ok();
    let mut networks = Networks::new_with_refreshed_list().ok();
    process::refresh(&mut system);

    // Información estática del procesador.
    println!("========== RUSTMONITOR ==========");

    println!(
        "Procesador: {}",
        cpu::get_brand(&system).unwrap_or("Desconocido")
    );

    println!(
        "Fabricante: {}",
        cpu::get_vendor(&system).unwrap_or("Desconocido")
    );

    println!("Arquitectura: {}", cpu::get_architecture());

    match cpu::get_physical_cores() {
        Ok(cores) => println!("Núcleos físicos: {}", cores),
        Err(_) => println!("Núcleos físicos: Desconocido"),
    }

    println!("Procesadores lógicos: {}", cpu::get_logical_cores(&system));

    // Actualización continua.
    let mut last_sample = Instant::now();
    loop {
        thread::sleep(Duration::from_secs(1).saturating_sub(last_sample.elapsed()));
        last_sample = Instant::now();

        cpu::refresh(&mut system);
        memory::refresh(&mut system);
        process::refresh(&mut system);

        let usage = cpu::get_usage(&system);
        let cores_usage = cpu::get_usage_per_core(&system);
        let frequencies = cpu::get_frequencies(&system);

        println!("\n========== RENDIMIENTO ==========");

        println!("Uso global: {:.2}%", usage);

        for (index, core_usage) in cores_usage.iter().enumerate() {
            println!("CPU {}: {:.2}%", index, core_usage);
        }

        for (index, frequency) in frequencies.iter().enumerate() {
            println!("Frecuencia CPU {}: {} MHz", index, frequency);
        }
        println!(
            "RAM: {:.2} / {:.2} GiB",
            memory::get_used_gib(&system),
            memory::get_total_gib(&system)
        );
        if let Some(disks) = &mut disks {
            disk::refresh(disks);
            for d in disk::get_usage(disks) {
                println!(
                    "Disco {}: {:.2} / {:.2} GiB",
                    d.mount.display(),
                    d.used_gib,
                    d.total_gib
                );
            }
        } else {
            println!("Discos: sin datos");
        }
        if let Some(networks) = &mut networks {
            network::refresh(networks);
            for n in network::get_traffic(networks) {
                println!(
                    "Red {}: {} B recibidos, {} B enviados desde la última muestra",
                    n.interface.to_string_lossy(),
                    n.received,
                    n.transmitted
                );
            }
        } else {
            println!("Red: sin datos");
        }
        for p in process::get_top_cpu(&system, 5) {
            println!(
                "PID {} {}: {:.2}% CPU, {:.2} GiB RAM",
                p.pid(),
                p.name().to_string_lossy(),
                p.cpu_usage(),
                p.memory() as f64 / 1_073_741_824.0
            );
        }
        if let Some(gpus) = &mut gpus {
            gpu::refresh(gpus);
        }
        if gpus.as_ref().is_none_or(|list| list.is_empty()) {
            println!("GPU: sin datos");
        }
        for g in gpus.iter().flat_map(gpu::get_usage) {
            println!(
                "GPU {}: {}, VRAM del monitor: {} GiB, VRAM total: {} GiB",
                g.model.unwrap_or("desconocida"),
                g.usage.map_or_else(|| "N/D".into(), |v| format!("{v:.2}%")),
                format_gib(g.used_gib),
                format_gib(g.total_gib)
            );
        }
        if let Some(components) = &mut components {
            temperature::refresh(components);
        }
        let mut readings = components
            .iter()
            .flat_map(temperature::get_temperatures)
            .peekable();
        if readings.peek().is_none() {
            println!("Temperatura: sin datos");
        }
        for (label, value) in readings {
            println!("{label}: {value:.1} °C");
        }
    }
}

fn format_gib(value: Option<f64>) -> String {
    value.map_or_else(|| "N/D".into(), |v| format!("{v:.2}"))
}
