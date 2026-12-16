
use sysinfo::System;
use std::thread;
use std::time::Duration;

fn main() {
    let mut system = System::new()
        .expect("Error al inicializar el monitor");

    system.refresh_cpu_usage();

    loop {
        thread::sleep(Duration::from_secs(1));

        system.refresh_cpu_usage();
        system.refresh_memory();

        println!("CPU: {:.2}%", system.global_cpu_usage());

        println!(
            "RAM: {:.2} / {:.2} GiB",
            system.used_memory() as f64 / 1024.0_f64.powi(3),
            system.total_memory() as f64 / 1024.0_f64.powi(3)
        );

        println!("----------------------------");
    }
}
