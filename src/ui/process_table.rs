use super::theme::*;
use crate::models::metrics::ProcessMetrics;
use egui::Ui;

fn normalized(percent: f32, count: usize) -> Option<f32> {
    (count > 0 && percent.is_finite() && percent >= 0.0).then(|| percent / count as f32)
}

pub fn show(
    ui: &mut Ui,
    cpu: &[ProcessMetrics],
    ram: &[ProcessMetrics],
    count: usize,
    by_ram: &mut bool,
) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            title(ui, "Procesos", if *by_ram { RAM } else { CPU });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.selectable_value(by_ram, true, text("RAM", 14.0, RAM));
                ui.selectable_value(by_ram, false, text("CPU", 14.0, CPU));
            });
        });
        ui.add_space(4.0);
        row(ui, "Nombre", "CPU total", "RAM", MUTED);
        let list = if *by_ram { ram } else { cpu };
        if list.is_empty() {
            ui.label(text("N/D", 15.0, MUTED));
        }
        for p in list {
            ui.separator();
            let cpu = normalized(p.cpu_percent, count)
                .map_or_else(|| "N/D".into(), |v| format!("{v:.1} %"));
            row(
                ui,
                &p.name,
                &cpu,
                &format!("{:.0} MiB", p.memory_gib * 1024.0),
                TEXT,
            );
        }
        ui.add_space(4.0);
        ui.label(text("CPU normalizada al total del equipo", 13.0, MUTED));
    });
}

fn row(ui: &mut Ui, name: &str, cpu: &str, ram: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        let width = ui.available_width() - ui.spacing().item_spacing.x * 2.0;
        for (value, w, align) in [
            (name, width - 156.0, egui::Align::Min),
            (cpu, 72.0, egui::Align::Max),
            (ram, 84.0, egui::Align::Max),
        ] {
            let layout = if align == egui::Align::Min {
                egui::Layout::left_to_right(egui::Align::Center)
            } else {
                egui::Layout::right_to_left(egui::Align::Center)
            };
            ui.allocate_ui_with_layout(egui::vec2(w, 21.0), layout, |ui| {
                ui.set_width(w);
                ui.add(egui::Label::new(text(value, 14.0, color)).truncate())
                    .on_hover_text(value);
            });
        }
    });
}

#[test]
fn one_busy_core_on_eight_threads() {
    assert_eq!(normalized(100.0, 8), Some(12.5));
    assert_eq!(normalized(300.0, 0), None);
}
