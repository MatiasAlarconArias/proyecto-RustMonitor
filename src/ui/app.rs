use super::dashboard::{self, Snapshot};
use crate::services::monitor::SystemMonitor;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Instant;

type Latest = Arc<Mutex<Option<Snapshot>>>;

struct App {
    latest: Latest,
    by_ram: bool,
    current: Option<Snapshot>,
    // Al destruir la ventana se desconecta el canal y se despierta el monitor.
    _stop: mpsc::Sender<()>,
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 720.0])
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
                by_ram: false,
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
    let Ok(mut monitor) = SystemMonitor::new() else {
        *latest.lock().unwrap() = Some(Snapshot::Failed);
        ctx.request_repaint();
        return;
    };
    let brand: Arc<str> = monitor
        .info
        .brand
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("N/D")
        .into();
    loop {
        let delay = monitor
            .next_update()
            .saturating_duration_since(Instant::now());
        if stop.recv_timeout(delay) != Err(mpsc::RecvTimeoutError::Timeout) {
            break;
        }
        let sample = Snapshot::new(monitor.update(), Arc::clone(&brand));
        *latest.lock().unwrap() = Some(sample);
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        if let Ok(mut slot) = self.latest.try_lock()
            && let Some(sample) = slot.take()
        {
            self.current = Some(sample);
        }
        dashboard::show(ui, self.current.as_ref(), &mut self.by_ram);
    }
}
