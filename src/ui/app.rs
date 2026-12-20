use super::charts::Charts;
use super::dashboard::{self, Snapshot};
use crate::models::history::ram_percent;
use crate::services::monitor::SystemMonitor;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Instant;

type Latest = Arc<Mutex<Option<(Instant, Snapshot)>>>;

struct App {
    latest: Latest,
    by_ram: bool,
    charts: Charts,
    current: Option<Snapshot>,
    // Al destruir la ventana se desconecta el canal y se despierta el monitor.
    _stop: mpsc::Sender<()>,
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([340.0, 260.0])
            .with_resizable(true),
        ..Default::default()
    };
    let mut worker = None;
    let result = eframe::run_native(
        "RustMonitor",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            cc.egui_ctx
                .global_style_mut(|style| style.animation_time = 0.0);
            let ctx = cc.egui_ctx.clone();
            let latest = Latest::default();
            let output = Arc::clone(&latest);
            let (stop, receiver) = mpsc::channel();
            worker = Some(
                thread::Builder::new()
                    .name("monitor".into())
                    .spawn(move || collect(ctx, output, receiver))?,
            );
            Ok(Box::new(App {
                latest,
                by_ram: true,
                charts: Charts::default(),
                current: None,
                _stop: stop,
            }))
        }),
    );
    // Esperamos fuera del bucle gráfico, incluso si eframe devuelve un error.
    if let Some(worker) = worker {
        worker.join().expect("Falló el hilo de monitoreo");
    }
    result
}

fn collect(ctx: egui::Context, latest: Latest, stop: mpsc::Receiver<()>) {
    let Ok(mut monitor) = SystemMonitor::for_dashboard() else {
        // El error de inicio se publica una sola vez, antes del bucle de muestreo.
        if let Ok(mut slot) = latest.lock() {
            *slot = Some((Instant::now(), Snapshot::Failed));
        }
        ctx.request_repaint();
        return;
    };
    let brand: Arc<str> = monitor
        .info
        .brand
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or_default()
        .into();
    let physical = monitor.info.physical_cores;
    loop {
        let delay = monitor
            .next_update()
            .saturating_duration_since(Instant::now());
        if stop.recv_timeout(delay) != Err(mpsc::RecvTimeoutError::Timeout) {
            break;
        }
        let at = Instant::now();
        let sample = Snapshot::new(monitor.update(), Arc::clone(&brand), physical);
        let Ok(mut slot) = latest.try_lock() else {
            continue;
        };
        let old = slot.replace((at, sample));
        drop(slot);
        drop(old);
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let incoming = self.latest.try_lock().ok().and_then(|mut slot| slot.take());
        if let Some((at, sample)) = incoming {
            if let Snapshot::Live {
                cpu,
                ram,
                gpus,
                cpu_temp,
                sensor_time,
                ..
            } = &sample
            {
                self.charts.cpu.record(at, *cpu);
                if let Some(time) = sensor_time {
                    self.charts.cpu_temp.record_interval(*time, *cpu_temp, 4);
                }
                self.charts.ram.record(at, ram_percent(*ram));
                self.charts.record_gpus(
                    at,
                    gpus.iter()
                        .map(|g| (&g.pci, g.readings.usage_percent, g.readings.temperature_c)),
                );
            }
            self.current = Some(sample);
        }
        dashboard::show(ui, self.current.as_ref(), &mut self.by_ram, &self.charts);
    }
}
