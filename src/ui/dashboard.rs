use super::charts::{Charts, Series};
use super::{process_table, theme::*};
use crate::models::history::ram_percent;
use crate::models::metrics::{ApplicationMemory, GpuReadings, ProcessMetrics, SystemMetrics};
use egui::{Color32, Frame, Rect, Ui};
use std::sync::Arc;

pub(super) struct GpuSnapshot {
    pub pci: sysinfo::PCI,
    pub readings: GpuReadings,
    name: Option<String>,
    total: Option<f64>,
}

pub(super) enum Snapshot {
    Failed,
    Live {
        brand: Arc<str>,
        logical: Vec<f32>,
        physical: Option<usize>,
        sensor_time: Option<std::time::Instant>,
        cpu_temp: Option<f32>,
        mhz: Option<f64>,
        cpu: Option<f32>,
        available_gib: Option<f64>,
        ram: Option<(f64, f64)>,
        gpus: Vec<GpuSnapshot>,

        top_cpu: Arc<Vec<ProcessMetrics>>,
        top_ram: Arc<Vec<ApplicationMemory>>,
    },
}

impl Snapshot {
    pub(super) fn new(sample: &SystemMetrics, brand: Arc<str>, physical: Option<usize>) -> Self {
        let cpu = sample.cpu.usage_percent;
        let used = sample.memory.used_gib;
        let total = sample.memory.total_gib;
        let frequencies = &sample.cpu.frequencies_mhz;
        let mhz = (!frequencies.is_empty() && !frequencies.contains(&0))
            .then(|| frequencies.iter().map(|n| *n as f64).sum::<f64>() / frequencies.len() as f64);
        Self::Live {
            brand,
            logical: sample.cpu.logical_percent.clone(),
            physical,
            sensor_time: sample.sensor_time,
            cpu_temp: cpu_temperature(&sample.temperatures_c),
            mhz,
            cpu: (!sample.cpu.logical_percent.is_empty() && (0.0..=100.0).contains(&cpu))
                .then_some(cpu),
            available_gib: sample.memory.available_gib,
            ram: (total.is_finite() && total > 0.0 && (0.0..=total).contains(&used))
                .then_some((used, total)),
            gpus: sample
                .gpus
                .iter()
                .map(|gpu| GpuSnapshot {
                    pci: gpu.pci.clone(),
                    name: gpu.model.as_ref().filter(|s| !s.trim().is_empty()).cloned(),
                    total: gpu.dedicated_gib.filter(|n| n.is_finite() && *n > 0.0),
                    readings: gpu.readings,
                })
                .collect(),

            top_cpu: Arc::clone(&sample.top_cpu),
            top_ram: Arc::clone(&sample.top_ram),
        }
    }
}

pub(super) fn show(ui: &mut Ui, sample: Option<&Snapshot>, by_ram: &mut bool, charts: &Charts) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let pad = padding(ui.available_width());
            header(ui, pad, sample);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let Some(
                        live @ Snapshot::Live {
                            logical,
                            available_gib,
                            ram,
                            gpus,
                            top_cpu,
                            top_ram,
                            ..
                        },
                    ) = sample
                    else {
                        ui.add_space(PAD);
                        ui.centered_and_justified(|ui| {
                            ui.label(if sample.is_none() {
                                "Preparando la primera muestra…"
                            } else {
                                "Métricas N/D"
                            })
                        });
                        return;
                    };
                    let width = ui.available_width();
                    let split = width >= TWO_COLUMNS;
                    let w = if split {
                        (width - 2. * pad - GAP) / 2.
                    } else {
                        width - 2. * pad
                    };
                    let inner = w - 2. * pad;
                    let small = inner < COMPACT;
                    let (cols, threads) = thread_grid(logical.len(), inner);
                    let graphs = if small { 304. } else { 162. };
                    let stats = summary_height(inner);
                    let cpu_h = 2. * pad + 48. + stats + 16. + graphs + 46. + threads as f32 * 38.;
                    let gpu_h =
                        2. * pad + 48. + stats + 16. + graphs + if small { 116. } else { 74. };
                    let top_h = if split { cpu_h.max(gpu_h) } else { cpu_h };
                    let adapter_h = if split && gpus.len() <= 1 {
                        top_h
                    } else {
                        gpu_h
                    };
                    let gpu_total = (adapter_h + GAP) * gpus.len().max(1) as f32 - GAP;
                    let top = if split {
                        top_h.max(gpu_total)
                    } else {
                        top_h + GAP + gpu_total
                    };
                    let lower = if small { 368. } else { 324. };
                    let height =
                        2. * pad + top + GAP + if split { lower } else { lower * 2. + GAP };
                    let (page, _) =
                        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                    let left = pad;
                    let right = if split { pad + w + GAP } else { pad };
                    let bottom = pad + top + GAP;
                    let cpu_rect = card(ui, area(page, left, pad, w, top_h), pad);
                    if ui.is_rect_visible(cpu_rect) {
                        cpu_panel(ui, cpu_rect, live, charts, cols, graphs);
                    }
                    let gpu_y = if split { pad } else { pad + top_h + GAP };
                    for i in 0..gpus.len().max(1) {
                        let r = card(
                            ui,
                            area(
                                page,
                                right,
                                gpu_y + i as f32 * (adapter_h + GAP),
                                w,
                                adapter_h,
                            ),
                            pad,
                        );
                        if ui.is_rect_visible(r) {
                            let gpu = gpus.get(i);
                            ui.push_id(("gpu", gpu.map(|g| &g.pci)), |ui| {
                                gpu_panel(ui, r, gpu, charts)
                            });
                        }
                    }
                    let r = card(ui, area(page, left, bottom, w, lower), pad);
                    if ui.is_rect_visible(r) {
                        ram_panel(ui, r, *ram, *available_gib, &charts.ram);
                    }
                    let list = card(
                        ui,
                        area(
                            page,
                            right,
                            if split { bottom } else { bottom + lower + GAP },
                            w,
                            lower,
                        ),
                        pad,
                    );
                    process_table::show(
                        ui,
                        list,
                        top_cpu,
                        top_ram,
                        logical.len(),
                        ram.map(|v| v.1),
                        by_ram,
                    );
                });
        });
}

fn header(ui: &mut Ui, pad: f32, sample: Option<&Snapshot>) {
    let (head, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 66.), egui::Sense::hover());
    ui.painter().rect_filled(head, 0, HEADER);
    heading(
        ui,
        area(head, pad + 4., 0., 196., 66.),
        Icon::Logo,
        "RustMonitor",
    );
    let (status, color) = match sample {
        Some(Snapshot::Live { .. }) => ("En vivo", GPU),
        Some(Snapshot::Failed) => ("Error", TEMP),
        None => ("Inicio", MUTED),
    };
    let badge = area(head, pad + 212., 19., 84., 28.);
    ui.painter()
        .rect_filled(badge, 14, color.gamma_multiply(0.14));
    ui.painter()
        .circle_filled(badge.left_center() + egui::vec2(15., 0.), 4., color);
    label(ui, area(badge, 27., 0., 52., 28.), status, 14., TEXT);
    if head.width() > 570. {
        ui.painter().vline(
            head.left() + pad + 317.,
            head.top() + 21. ..=head.top() + 45.,
            (1., GRID),
        );
        label(
            ui,
            area(head, pad + 338., 0., 200., 66.),
            "Monitor de rendimiento",
            15.,
            MUTED,
        );
    }
}

fn thread_grid(count: usize, width: f32) -> (usize, usize) {
    let capacity = ((width + 10.) / 68.).floor().max(1.) as usize;
    let rows = count.div_ceil(capacity).max(1);
    (count.div_ceil(rows).max(1), rows)
}

#[test]
fn balances_logical_processors() {
    assert_eq!(thread_grid(16, 634.), (8, 2));
    assert_eq!(thread_grid(16, 348.), (4, 4));
    assert_eq!(thread_grid(0, 300.), (1, 1));
}

fn summary_height(inner: f32) -> f32 {
    if inner < COMPACT { 116. } else { 54. }
}

fn cpu_panel(
    ui: &mut Ui,
    cpu_rect: Rect,
    live: &Snapshot,
    charts: &Charts,
    cols: usize,
    graphs: f32,
) {
    let Snapshot::Live {
        brand,
        physical,
        logical,
        mhz,
        cpu,
        cpu_temp,
        ..
    } = live
    else {
        return;
    };
    let inner = cpu_rect.width();
    let mut header = cpu_rect;
    if inner >= COMPACT {
        header.max.x -= 109.;
        label(
            ui,
            area(cpu_rect, inner - 101., 0., 101., 28.),
            "Potencia   N/D",
            LABEL,
            MUTED,
        );
    }
    device_header(ui, header, Icon::Cpu, "CPU", brand);
    let freq = mhz.map_or_else(nd, |v| format!("{:.2} GHz", v / 1000.));
    summary(
        ui,
        cpu_rect,
        CPU,
        *cpu,
        &[
            (
                "Temperatura",
                cpu_temp.map_or_else(nd, |v| format!("{v:.0} °C")),
                TEMP,
            ),
            ("Frec. media", freq, TEXT),
            ("Frec. máx.", nd(), TEXT),
        ],
    );
    let y = 64. + summary_height(inner);
    let chart_rect = area(cpu_rect, 0., y, inner, graphs);
    graph_pair(ui, chart_rect, &charts.cpu, &charts.cpu_temp, CPU);
    let info = area(cpu_rect, 0., y + graphs + 14., inner, 22.);
    label(
        ui,
        area(info, 0., 0., inner * 0.52, 22.),
        "Procesadores lógicos",
        14.,
        TEXT,
    );
    let cores = physical.map_or_else(nd, |v| v.to_string());
    let count = if logical.is_empty() {
        nd()
    } else {
        logical.len().to_string()
    };
    ui.painter().text(
        info.right_center(),
        egui::Align2::RIGHT_CENTER,
        format!("{cores} físicos  ·  {count} lógicos"),
        egui::FontId::proportional(13.),
        MUTED,
    );
    for (i, &value) in logical.iter().enumerate() {
        let step = (inner + 10.) / cols as f32;
        let cell = area(
            cpu_rect,
            (i % cols) as f32 * step,
            y + graphs + 46. + (i / cols) as f32 * 38.,
            step - 10.,
            32.,
        );
        let valid = (0.0..=100.0).contains(&value);
        let usage = if valid { format!("{value:.0}%") } else { nd() };
        label(
            ui,
            area(cell, 0., 0., cell.width(), 16.),
            &format!("L{}  {usage}", i + 1),
            12.,
            MUTED,
        );
        if valid {
            bar(ui, area(cell, 0., 21., cell.width(), 6.), value / 100., CPU);
        }
    }
}

fn gpu_panel(ui: &mut Ui, r: Rect, gpu: Option<&GpuSnapshot>, charts: &Charts) {
    let inner = r.width();
    let small = inner < COMPACT;
    let y = 64. + summary_height(inner);

    let data = gpu.map(|g| g.readings).unwrap_or_default();
    device_header(
        ui,
        r,
        Icon::Gpu,
        "GPU",
        gpu.and_then(|g| g.name.as_deref()).unwrap_or("N/D"),
    );
    let unit = |n: Option<u32>, u: &str| n.map_or_else(nd, |n| format!("{n} {u}"));
    summary(
        ui,
        r,
        GPU,
        data.usage_percent.map(|n| n as f32),
        &[
            ("Temperatura", unit(data.temperature_c, "°C"), TEMP),
            ("Núcleo", unit(data.clock_mhz, "MHz"), TEXT),
            ("Memoria", unit(data.memory_clock_mhz, "MHz"), TEXT),
        ],
    );
    let vram = data.memory_gib.map_or_else(
        || {
            gpu.and_then(|g| g.total)
                .map_or_else(nd, |t| format!("N/D / {t:.2} GiB"))
        },
        |(u, t)| format!("{u:.2} / {t:.2} GiB"),
    );
    let power = data.power_w.map_or_else(nd, |v| format!("{v:.1} W"));
    let fan = unit(data.fan_rpm, "RPM");
    let fields = [("Potencia", power), ("Ventilador", fan), ("VRAM", vram)];
    for (index, (name, value)) in fields.iter().enumerate() {
        let (x, dy, width) = if small && index == 2 {
            (0., 54., inner)
        } else {
            let step = inner * if small { 0.5 } else { 0.30 };
            (
                index as f32 * step,
                0.,
                if index == 2 { inner - 2. * step } else { step },
            )
        };
        metric(ui, area(r, x, y + dy, width, 48.), name, value, TEXT);
    }
    let start = y + if small { 116. } else { 68. };

    let Some(series) = gpu.and_then(|g| charts.gpu(&g.pci)) else {
        return;
    };

    graph_pair(
        ui,
        area(r, 0., start, inner, r.height() - start),
        &series.usage,
        &series.temperature,
        GPU,
    )
}

fn ram_panel(
    ui: &mut Ui,
    r: Rect,
    ram: Option<(f64, f64)>,
    available_gib: Option<f64>,
    series: &Series,
) {
    let inner = r.width();
    let small = inner < COMPACT;
    heading(ui, area(r, 0., 0., inner, 28.), Icon::Ram, "RAM");
    let amount = ram.map_or_else(nd, |(u, t)| format!("{u:.1} / {t:.1} GiB"));
    let pct = ram_percent(ram).map_or_else(nd, |v| format!("{v:.0} %"));
    let free = available_gib.map_or_else(nd, |v| format!("{v:.2} GiB"));
    label(
        ui,
        area(r, 0., 42., if small { inner } else { inner * 0.53 }, 52.),
        &amount,
        38.,
        TEXT,
    );
    let x = if small { 0. } else { inner * 0.54 };
    let yy = if small { 100. } else { 44. };
    let step = (inner - x) * 0.42;
    metric(ui, area(r, x, yy, step, 48.), "Uso", &pct, RAM);
    metric(
        ui,
        area(r, x + step, yy, inner - x - step, 48.),
        "Disponible",
        &free,
        TEXT,
    );
    series.show(
        ui,
        area(r, 0., yy + 68., inner, r.height() - yy - 68.),
        "Uso de RAM",
        RAM,
    );
}

fn cpu_temperature(sensors: &[(String, f32)]) -> Option<f32> {
    let mut matches = sensors.iter().filter(|(name, v)| {
        v.is_finite()
            && ["CPU Package", "CPU (Tctl/Tdie)", "CPU Die (average)"]
                .iter()
                .any(|key| name.trim().eq_ignore_ascii_case(key))
    });
    let value = matches.next()?.1;
    matches.next().is_none().then_some(value)
}

#[test]
fn ignores_ambiguous_sensors() {
    assert_eq!(cpu_temperature(&[("System".into(), 31.)]), None);
    assert_eq!(cpu_temperature(&[("CPU Package".into(), 67.)]), Some(67.));
    assert_eq!(
        cpu_temperature(&[("CPU Package".into(), 67.), ("CPU Package".into(), 69.)]),
        None
    );
}

fn nd() -> String {
    "N/D".into()
}

fn device_header(ui: &Ui, r: Rect, icon: Icon, name: &str, model: &str) {
    heading(ui, area(r, 0., 0., 88., 28.), icon, name);
    label(
        ui,
        area(r, 94., 0., r.width() - 94., 28.),
        model,
        15.,
        MUTED,
    );
}

fn summary(
    ui: &Ui,
    r: Rect,
    color: Color32,
    usage: Option<f32>,
    fields: &[(&str, String, Color32); 3],
) {
    let small = r.width() < COMPACT;
    let step = if small {
        r.width() / 2.
    } else {
        r.width() * 0.24
    };
    let hero = if small { step } else { r.width() - 3. * step };
    label(
        ui,
        area(r, 0., 44., hero - 6., 54.),
        &usage.map_or_else(nd, |v| format!("{v:.0} %")),
        HERO,
        if usage.is_some() { color } else { QUIET },
    );
    for (i, (key, value, tint)) in fields.iter().enumerate() {
        let (x, y) = if small && i > 0 {
            ((i - 1) as f32 * step, 108.)
        } else {
            (hero + i as f32 * step, 48.)
        };
        metric(ui, area(r, x, y, step, 48.), key, value, *tint);
    }
}

fn graph_pair(ui: &mut Ui, r: Rect, usage: &Series, temp: &Series, color: egui::Color32) {
    let (a, b) = if r.width() < COMPACT {
        let h = (r.height() - 14.) / 2.;
        (
            area(r, 0., 0., r.width(), h),
            area(r, 0., h + 14., r.width(), h),
        )
    } else {
        let w = (r.width() - GAP) / 2.;
        (
            area(r, 0., 0., w, r.height()),
            area(r, w + GAP, 0., w, r.height()),
        )
    };
    usage.show(ui, a, "Uso", color);
    temp.show(ui, b, "Temperatura", TEMP);
}

// Conserva la prueba del formato de red sin incluirlo en el dashboard.
#[cfg(test)]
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
            Snapshot::new(&data, "test".into(), None),
            Snapshot::Live {
                cpu: None,
                ram: None,
                ..
            }
        ));
        data.cpu.logical_percent.push(0.0);
        assert!(matches!(
            Snapshot::new(&data, "test".into(), None),
            Snapshot::Live { cpu: Some(0.0), .. }
        ));
    }

    #[test]
    fn local_memory_and_engine_sum_are_not_global() {
        let mut data = SystemMetrics::default();
        for dedicated_gib in [None, Some(8.0)] {
            data.gpus.push(GpuMetrics {
                pci: "0000:01:00.0".parse().unwrap(),
                model: None,
                readings: GpuReadings::default(),
                engine_sum_percent: Some(120.0),
                monitor_local_gib: Some(1.0),
                dedicated_gib,
            });
        }
        let Snapshot::Live { gpus, .. } = Snapshot::new(&data, "test".into(), None) else {
            panic!()
        };
        assert_eq!(
            gpus.into_iter()
                .map(|g| (g.name, g.total, g.readings))
                .collect::<Vec<_>>(),
            [
                (None, None, GpuReadings::default()),
                (None, Some(8.0), GpuReadings::default())
            ]
        );
    }
}
