use super::charts::{Charts, Series};
use super::{process_table, theme::*};
use crate::models::history::ram_percent;
use crate::models::metrics::{DiskCapacity, NetworkMetrics, ProcessMetrics, SystemMetrics};
use egui::{Color32, Frame, Ui};
use std::sync::Arc;

pub(super) enum Snapshot {
    Failed,
    Live {
        brand: Arc<str>,
        logical: usize,
        mhz: Option<f64>,
        cpu: Option<f32>,
        ram: Option<(f64, f64)>,
        gpus: Vec<(Option<String>, Option<f64>)>,
        temperatures: Arc<Vec<(String, f32)>>,
        networks: Vec<NetworkMetrics>,
        disks: Arc<Vec<DiskCapacity>>,
        top_cpu: Arc<Vec<ProcessMetrics>>,
        top_ram: Arc<Vec<ProcessMetrics>>,
    },
}

impl Snapshot {
    pub(super) fn new(sample: &SystemMetrics, brand: Arc<str>) -> Self {
        let cpu = sample.cpu.usage_percent;
        let used = sample.memory.used_gib;
        let total = sample.memory.total_gib;
        let frequencies = &sample.cpu.frequencies_mhz;
        let mhz = (!frequencies.is_empty() && !frequencies.contains(&0))
            .then(|| frequencies.iter().map(|n| *n as f64).sum::<f64>() / frequencies.len() as f64);
        Self::Live {
            brand,
            logical: sample.cpu.logical_percent.len(),
            mhz,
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
            temperatures: Arc::clone(&sample.temperatures_c),
            networks: sample.networks.clone(),
            disks: Arc::clone(&sample.disks),
            top_cpu: Arc::clone(&sample.top_cpu),
            top_ram: Arc::clone(&sample.top_ram),
        }
    }
}

pub(super) fn show(ui: &mut Ui, sample: Option<&Snapshot>, by_ram: &mut bool, charts: &Charts) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG).inner_margin(18))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (logo, _) =
                    ui.allocate_exact_size(egui::vec2(25.0, 24.0), egui::Sense::hover());
                for (i, height) in [10.0, 22.0, 16.0].into_iter().enumerate() {
                    let pos = logo.left_bottom() + egui::vec2(i as f32 * 8.0, -height);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(pos, egui::vec2(5.0, height)),
                        2,
                        CPU,
                    );
                }
                ui.label(text("RustMonitor", 23.0, TEXT).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (status, color) = match sample {
                        Some(Snapshot::Live { .. }) => ("En vivo", GPU),
                        Some(Snapshot::Failed) => ("Error de inicio", TEMP),
                        None => ("Iniciando", MUTED),
                    };
                    ui.label(text(status, 14.0, color));
                    let (dot, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, color);
                });
            });
            ui.add_space(12.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
                    resources(ui, sample, by_ram, charts);
                });
        });
}

fn resources(ui: &mut Ui, sample: Option<&Snapshot>, by_ram: &mut bool, charts: &Charts) {
    let Some(Snapshot::Live {
        brand,
        logical,
        mhz,
        cpu,
        ram,
        gpus,
        temperatures,
        networks,
        disks,
        top_cpu,
        top_ram,
    }) = sample
    else {
        ui.label(text(
            if sample.is_none() {
                "Preparando la primera muestra…"
            } else {
                "Métricas N/D"
            },
            16.0,
            MUTED,
        ));
        return;
    };
    columns(
        ui,
        |ui| {
            let freq = mhz.map(|v| format!("{:.2} GHz · media", v / 1000.0));
            meter(ui, "CPU", CPU, *cpu, brand, freq.as_deref(), &charts.cpu);
        },
        |ui| {
            let detail = ram.map_or_else(
                || "N/D".into(),
                |(u, t)| format!("{u:.2} GiB de {t:.2} GiB"),
            );
            meter(
                ui,
                "RAM",
                RAM,
                ram_percent(*ram),
                &detail,
                Some("Memoria en uso"),
                &charts.ram,
            );
        },
    );
    if gpus.is_empty() {
        adapter(ui, None, None);
    }
    for (name, total) in gpus {
        adapter(ui, name.as_deref(), *total);
    }
    columns(
        ui,
        |ui| {
            process_table::show(ui, top_cpu, top_ram, *logical, by_ram);
        },
        |ui| {
            card(ui, |ui| {
                title(ui, "Red", CPU);
                if networks.is_empty() {
                    ui.label(text("N/D", 16.0, MUTED));
                }
                for n in networks {
                    ui.label(text(&n.interface, 14.0, MUTED));
                    pair(
                        ui,
                        text("Descarga", 15.0, TEXT),
                        text(rate(n.received_bytes_per_sec), 17.0, CPU),
                    );
                    pair(
                        ui,
                        text("Subida", 15.0, TEXT),
                        text(rate(n.transmitted_bytes_per_sec), 17.0, GPU),
                    );
                }
            });
            card(ui, |ui| {
                title(ui, "Almacenamiento", RAM);
                ui.label(text("Capacidad ocupada / total", 14.0, MUTED));
                if disks.is_empty() {
                    ui.label(text("N/D", 16.0, MUTED));
                }
                for disk in disks.iter() {
                    let value = if disk.total_gib > 0.0 {
                        format!("{:.1} / {:.1} GiB", disk.used_gib, disk.total_gib)
                    } else {
                        "N/D".into()
                    };
                    pair(
                        ui,
                        text(disk.mount.to_string_lossy(), 15.0, TEXT),
                        text(value, 15.0, TEXT),
                    );
                }
            });
        },
    );

    card(ui, |ui| {
        ui.horizontal(|ui| {
            title(ui, "Temperaturas", TEMP);
            if temperatures.is_empty() {
                ui.label(text("N/D", 16.0, MUTED));
            }
        });
        for (label, c) in temperatures.iter() {
            let value = if c.is_finite() {
                format!("{c:.1} °C")
            } else {
                "N/D".into()
            };
            pair(ui, text(label, 15.0, TEXT), text(value, 16.0, TEMP));
        }
    });
}

fn columns(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    if ui.available_width() >= 680.0 {
        ui.columns(2, |cols| {
            left(&mut cols[0]);
            right(&mut cols[1]);
        });
    } else {
        left(ui);
        right(ui);
    }
}

fn meter(
    ui: &mut Ui,
    title_text: &str,
    color: Color32,
    percent: Option<f32>,
    detail: &str,
    hint: Option<&str>,
    series: &Series,
) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            title(ui, title_text, color);
            if let Some(hint) = hint {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(text(hint, 14.0, MUTED));
                });
            }
        });
        ui.label(
            text(
                percent.map_or_else(|| "N/D".into(), |v| format!("{v:.1} %")),
                36.0,
                color,
            )
            .strong(),
        );
        ui.add(egui::Label::new(text(detail, 15.0, TEXT)).truncate())
            .on_hover_text(detail);
        ui.add_space(3.0);
        let (track, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 7.0), egui::Sense::hover());
        ui.painter().rect_filled(track, 4, LINE);
        if let Some(v) = percent {
            let mut fill = track;
            fill.set_width(track.width() * v / 100.0);
            ui.painter().rect_filled(fill, 4, color);
        }
        series.show(ui, title_text, color);
    });
}

fn adapter(ui: &mut Ui, name: Option<&str>, total: Option<f64>) {
    columns(
        ui,
        |ui| {
            card(ui, |ui| {
                title(ui, "GPU", GPU);
                ui.label(text(name.unwrap_or("N/D"), 19.0, TEXT));
                ui.label(text("Uso global   N/D", 14.0, MUTED));
            })
        },
        |ui| {
            card(ui, |ui| {
                title(ui, "VRAM", VRAM);
                ui.label(text(
                    total.map_or_else(|| "N/D".into(), |t| format!("{t:.2} GiB dedicados")),
                    19.0,
                    TEXT,
                ));
                ui.label(text("Memoria en uso global   N/D", 14.0, MUTED));
            })
        },
    );
}

fn rate(bytes: f64) -> String {
    if !bytes.is_finite() || bytes < 0.0 {
        return "N/D".into();
    }
    let mut value = bytes;
    let mut unit = "B/s";
    for next in ["KiB/s", "MiB/s", "GiB/s"] {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    format!("{value:.1} {unit}")
}

#[test]
fn binary_rates() {
    assert_eq!(rate(1536.0), "1.5 KiB/s");
    assert_eq!(rate(f64::NAN), "N/D");
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::metrics::GpuMetrics;

    #[test]
    fn missing_data_is_distinct_from_idle_cpu() {
        let mut data = SystemMetrics::default();
        assert!(matches!(
            Snapshot::new(&data, "test".into()),
            Snapshot::Live {
                cpu: None,
                ram: None,
                ..
            }
        ));
        data.cpu.logical_percent.push(0.0);
        assert!(matches!(
            Snapshot::new(&data, "test".into()),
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
        let Snapshot::Live { gpus, .. } = Snapshot::new(&data, "test".into()) else {
            panic!()
        };
        assert_eq!(gpus, [(None, None), (None, Some(8.0))]);
    }
}
