use super::theme::*;
use crate::models::metrics::{ApplicationMemory, ProcessMetrics};
use egui::Ui;

fn normalized(percent: f32, count: usize) -> Option<f32> {
    (count > 0 && percent.is_finite() && percent >= 0.0).then(|| percent / count as f32)
}

fn share(gib: f64, total: Option<f64>) -> Option<f64> {
    let total = total?;
    (total.is_finite() && total > 0. && gib.is_finite() && gib >= 0.).then(|| 100. * gib / total)
}

#[test]
fn uses_total_ram_for_percent() {
    assert_eq!(share(2., Some(16.)), Some(12.5));
    assert_eq!(share(1., Some(0.)), None);
    assert_eq!(share(1., None), None);
}

pub fn show(
    ui: &mut Ui,
    r: egui::Rect,
    cpu: &[ProcessMetrics],
    ram: &[ApplicationMemory],
    count: usize,
    total: Option<f64>,
    by_ram: &mut bool,
) {
    let w = r.width();
    let small = w < 400.;
    let toggle = area(r, w - 54., 0., 54., 28.);
    if ram.is_empty() || cpu.is_empty() {
        *by_ram = !ram.is_empty();
    } else if ui
        .put(
            toggle,
            egui::Button::new(if *by_ram { "CPU" } else { "RAM" })
                .fill(SURFACE)
                .corner_radius(8),
        )
        .on_hover_text("Cambiar ranking")
        .clicked()
    {
        *by_ram = !*by_ram;
    }
    let title = match (*by_ram, small) {
        (true, false) => "Top 5 aplicaciones por RAM",
        (true, true) => "Top 5 por RAM",
        (false, false) => "Top 5 procesos por CPU",
        (false, true) => "Top 5 por CPU",
    };
    heading(ui, area(r, 0., 0., w - 64., 28.), Icon::Apps, title);
    let x = if small { w - 145. } else { w * 0.44 };
    let has_percent = if *by_ram { total.is_some() } else { count > 0 };
    let end = if has_percent { w - 62. } else { w };
    let head = area(r, 0., 42., w, 24.);
    label(
        ui,
        area(head, 0., 0., x, 24.),
        if *by_ram { "Aplicación" } else { "Proceso" },
        LABEL,
        MUTED,
    );
    label(ui, area(head, x, 0., 84., 24.), "Memoria", LABEL, MUTED);
    if has_percent {
        label(
            ui,
            area(head, end, 0., 62., 24.),
            if *by_ram { "% del total" } else { "CPU total" },
            LABEL,
            MUTED,
        );
    }
    let n = if *by_ram { ram.len() } else { cpu.len() };
    let h = (r.height() - 70.) / 5.;
    for i in 0..n.min(5) {
        let (name, gib, percent) = if *by_ram {
            let a = &ram[i];
            let base = a.name.strip_suffix(".exe").unwrap_or(&a.name);
            let name = if a.processes > 1 {
                format!("{base} ({})", a.processes)
            } else {
                base.into()
            };
            (name, a.memory_gib, share(a.memory_gib, total))
        } else {
            let p = &cpu[i];
            (
                p.name.clone(),
                p.memory_gib,
                normalized(p.cpu_percent, count).map(f64::from),
            )
        };
        let row = area(r, 0., 70. + i as f32 * h, w, h);
        ui.painter().hline(row.x_range(), row.top(), (1., GRID));
        let line = if small { h - 10. } else { h };
        label(
            ui,
            area(row, 0., 0., 22., line),
            &format!("{}.", i + 1),
            14.,
            MUTED,
        );
        label(ui, area(row, 22., 0., x - 30., line), &name, 15., TEXT);
        let mem = if gib >= 1. {
            format!("{gib:.2} GiB")
        } else {
            format!("{:.0} MiB", gib * 1024.)
        };
        label(ui, area(row, x, 0., 82., line), &mem, 15., TEXT);
        if let Some(v) = percent {
            label(
                ui,
                area(row, end, 0., 62., line),
                &format!("{v:.1} %"),
                15.,
                TEXT,
            );
        }
        let track = if small {
            area(row, 22., h - 11., w - 22., 5.)
        } else {
            area(row, x + 88., line / 2. - 4., end - x - 106., 8.)
        };
        let fraction = if *by_ram && ram[0].memory_gib > 0. {
            gib / ram[0].memory_gib
        } else {
            let Some(value) = percent else {
                continue;
            };
            value / 100.
        };
        bar(ui, track, fraction as f32, if *by_ram { RAM } else { CPU });
    }
}

#[test]
fn one_busy_core_on_eight_threads() {
    assert_eq!(normalized(100.0, 8), Some(12.5));
    assert_eq!(normalized(300.0, 0), None);
}
