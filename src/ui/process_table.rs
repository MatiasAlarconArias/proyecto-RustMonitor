use super::theme::*;
use crate::models::metrics::{ApplicationMemory, ProcessMetrics};
use egui::Ui;

fn normalized(percent: f32, count: usize) -> Option<f32> {
    (count > 0 && percent.is_finite() && percent >= 0.0).then(|| percent / count as f32)
}

pub fn show(
    ui: &mut Ui,
    cpu: &[ProcessMetrics],
    ram: &[ApplicationMemory],
    count: usize,
    by_ram: &mut bool,
) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            if *by_ram {
                title(ui, "Top 5 apps", RAM);
            } else {
                title(ui, "Procesos", CPU);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.selectable_value(by_ram, true, text("RAM", 14.0, RAM));
                ui.selectable_value(by_ram, false, text("CPU", 14.0, CPU));
            });
        });
        ui.add_space(4.0);
        if *by_ram {
            show_ram(ui, ram);
            return;
        }
        row(ui, "Nombre", "CPU total", "RAM", MUTED);
        let list = cpu;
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

fn show_ram(ui: &mut Ui, apps: &[ApplicationMemory]) {
    let Some(first) = apps.first() else {
        ui.label(text("N/D", 15.0, MUTED));
        return;
    };
    for (i, app) in apps.iter().enumerate() {
        let name = if app.name.is_empty() {
            "N/D"
        } else {
            &app.name
        };
        let label = if app.processes > 1 {
            format!("{}. {name} ({})", i + 1, app.processes)
        } else {
            format!("{}. {name}", i + 1)
        };
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 98.0).max(1.0);
            ui.allocate_ui(egui::vec2(width, 18.0), |ui| {
                ui.set_width(width);
                ui.add(egui::Label::new(text(&label, 14.0, TEXT)).truncate())
                    .on_hover_text(label);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(text(
                    format!("{:.0} MiB", app.memory_gib * 1024.0),
                    14.0,
                    RAM,
                ));
            });
        });
        let (track, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
        ui.painter().rect_filled(track, 2, LINE);
        if first.memory_gib > 0.0 {
            let mut fill = track;
            fill.set_width(track.width() * (app.memory_gib / first.memory_gib) as f32);
            ui.painter().rect_filled(fill, 2, RAM);
        }
    }
    ui.label(text("Barras relativas al mayor consumo", 13.0, MUTED));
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
