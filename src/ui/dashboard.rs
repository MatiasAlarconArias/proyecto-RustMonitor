use crate::models::metrics::SystemMetrics;
use egui::{Color32, Frame, RichText, Ui};

const MINT: Color32 = Color32::from_rgb(79, 231, 187);
const BLUE: Color32 = Color32::from_rgb(113, 177, 255);
const MUTED: Color32 = Color32::from_rgb(166, 181, 202);
const TEXT: Color32 = Color32::from_rgb(238, 244, 252);

pub(super) enum Snapshot {
    Failed,
    Live {
        cpu: Option<f32>,
        ram: Option<(f64, f64)>,
        gpus: Vec<(Option<String>, Option<f64>)>,
    },
}

impl From<&SystemMetrics> for Snapshot {
    fn from(sample: &SystemMetrics) -> Self {
        let cpu = sample.cpu.usage_percent;
        let used = sample.memory.used_gib;
        let total = sample.memory.total_gib;
        Self::Live {
            cpu: (!sample.cpu.logical_percent.is_empty() && (0.0..=100.0).contains(&cpu))
                .then_some(cpu),
            ram: (total.is_finite() && total > 0.0 && (0.0..=total).contains(&used))
                .then_some((used, total)),
            gpus: sample
                .gpus
                .iter()
                .map(|gpu| {
                    (
                        gpu.model.as_ref().filter(|s| !s.trim().is_empty()).cloned(),
                        gpu.dedicated_gib.filter(|n| n.is_finite() && *n >= 0.0),
                    )
                })
                .collect(),
        }
    }
}

pub(super) fn show(ui: &mut Ui, sample: Option<&Snapshot>) {
    let (status, cpu, ram, gpus) = match sample {
        Some(Snapshot::Live { cpu, ram, gpus }) => ("En vivo", *cpu, *ram, gpus.as_slice()),
        Some(Snapshot::Failed) => ("Error de inicio", None, None, &[][..]),
        None => ("Iniciando", None, None, &[][..]),
    };
    let background = Frame::new()
        .fill(Color32::from_rgb(13, 18, 27))
        .inner_margin(18);
    egui::CentralPanel::default()
        .frame(background)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("RustMonitor").strong().size(23.0).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(status).size(14.0).color(
                        if cpu.is_some() || ram.is_some() {
                            MINT
                        } else {
                            MUTED
                        },
                    ));
                });
            });
            ui.add_space(12.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 9.0;
                    meter(
                        ui,
                        "CPU  /  Uso global",
                        cpu.map(|v| format!("{v:.1} %")),
                        cpu.map(|v| v / 100.0),
                        MINT,
                    );
                    meter(
                        ui,
                        "RAM  /  Usada y total",
                        ram.map(|(used, total)| format!("{used:.2} / {total:.2} GiB")),
                        ram.map(|(used, total)| (used / total) as f32),
                        BLUE,
                    );
                    if gpus.is_empty() {
                        adapter(ui, None, None);
                    }
                    for (name, total) in gpus {
                        adapter(ui, name.as_deref(), *total);
                    }
                });
        });
}

fn card(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(Color32::from_rgb(25, 33, 47))
        .corner_radius(10)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.0;
            contents(ui);
        });
}

fn meter(ui: &mut Ui, title: &str, value: Option<String>, fraction: Option<f32>, color: Color32) {
    card(ui, |ui| {
        ui.label(RichText::new(title).size(14.0).color(MUTED));
        ui.label(
            RichText::new(value.as_deref().unwrap_or("N/D"))
                .size(27.0)
                .strong()
                .color(TEXT),
        );
        let (track, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(track, 3, Color32::from_rgb(49, 62, 81));
        if let Some(ratio) = fraction {
            let mut fill = track;
            fill.set_width(track.width() * ratio);
            ui.painter().rect_filled(fill, 3, color);
        }
    });
}

fn adapter(ui: &mut Ui, name: Option<&str>, total: Option<f64>) {
    card(ui, |ui| {
        ui.label(RichText::new("GPU  /  Adaptador").size(14.0).color(MUTED));
        ui.label(
            RichText::new(name.unwrap_or("N/D"))
                .size(20.0)
                .strong()
                .color(TEXT),
        );
        let capacity = total.map_or_else(|| "N/D".into(), |v| format!("{v:.2} GiB"));
        ui.label(
            RichText::new(format!("VRAM dedicada total  ·  {capacity}"))
                .size(15.0)
                .color(MUTED),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::metrics::GpuMetrics;

    #[test]
    fn missing_data_is_distinct_from_idle_cpu() {
        let mut data = SystemMetrics::default();
        assert!(matches!(
            Snapshot::from(&data),
            Snapshot::Live {
                cpu: None,
                ram: None,
                ..
            }
        ));
        data.cpu.logical_percent.push(0.0);
        assert!(matches!(
            Snapshot::from(&data),
            Snapshot::Live { cpu: Some(0.0), .. }
        ));
    }

    #[test]
    fn only_dedicated_capacity_is_displayed() {
        let mut data = SystemMetrics::default();
        for dedicated_gib in [None, Some(8.0)] {
            data.gpus.push(GpuMetrics {
                model: None,
                engine_sum_percent: Some(120.0),
                monitor_local_gib: Some(1.0),
                dedicated_gib,
            });
        }
        let Snapshot::Live { gpus, .. } = Snapshot::from(&data) else {
            panic!()
        };
        assert_eq!(gpus, [(None, None), (None, Some(8.0))]);
    }
}
