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
                                "No se pudo iniciar el monitor"
                            })
                        });
                        return;
                    };
                    let width = ui.available_width();
                    let full = width - 2. * pad;
                    let split = width >= TWO_COLUMNS && !gpus.is_empty();
                    let w = if split { (full - GAP) / 2. } else { full };
                    let inner = w - 2. * pad;
                    let (cols, threads) = thread_grid(logical.len(), inner);
                    let graphs = graph_height(inner, &charts.cpu, &charts.cpu_temp);
                    let cpu_h = 2. * pad
                        + 64.
                        + summary_height(inner)
                        + graphs
                        + if logical.is_empty() {
                            0.
                        } else {
                            46. + threads as f32 * 38.
                        };
                    let gpu_height = |g: &GpuSnapshot| {
                        let h = charts
                            .gpu(&g.pci)
                            .map_or(0., |c| graph_height(inner, &c.usage, &c.temperature));
                        2. * pad + gpu_details_start(inner, g) + h
                    };
                    let gpu_total = gpus.iter().map(gpu_height).sum::<f32>()
                        + GAP * gpus.len().saturating_sub(1) as f32;
                    let top = if split {
                        cpu_h.max(gpu_total)
                    } else {
                        cpu_h + gpu_total + if gpus.is_empty() { 0. } else { GAP }
                    };
                    let top_h = if split && gpus.len() == 1 { top } else { cpu_h };
                    let has_ram = ram.is_some() || available_gib.is_some() || charts.ram.has_data();
                    let has_list = !top_cpu.is_empty() || !top_ram.is_empty();
                    let both = width >= TWO_COLUMNS && has_ram && has_list;
                    let lower_w = if both { (full - GAP) / 2. } else { full };
                    let lower = if lower_w - 2. * pad < COMPACT {
                        368.
                    } else {
                        324.
                    };
                    let rows = if both {
                        1
                    } else {
                        usize::from(has_ram) + usize::from(has_list)
                    };
                    let height = 2. * pad + top + (lower + GAP) * rows as f32;
                    let (page, _) =
                        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                    let left = pad;
                    let right = if split { pad + w + GAP } else { pad };
                    let bottom = pad + top + GAP;
                    let cpu_rect = card(ui, area(page, left, pad, w, top_h), pad);
                    if ui.is_rect_visible(cpu_rect) {
                        cpu_panel(ui, cpu_rect, live, charts, cols, graphs);
                    }
                    let mut gpu_y = if split { pad } else { pad + top_h + GAP };
                    for gpu in gpus {
                        let h = if split && gpus.len() == 1 {
                            top
                        } else {
                            gpu_height(gpu)
                        };
                        let r = card(ui, area(page, right, gpu_y, w, h), pad);
                        if ui.is_rect_visible(r) {
                            ui.push_id(("gpu", &gpu.pci), |ui| gpu_panel(ui, r, gpu, charts));
                        }
                        gpu_y += h + GAP;
                    }
                    if has_ram {
                        let r = card(ui, area(page, left, bottom, lower_w, lower), pad);
                        if ui.is_rect_visible(r) {
                            ram_panel(ui, r, *ram, *available_gib, &charts.ram);
                        }
                    }
                    if has_list {
                        let x = if both { left + lower_w + GAP } else { left };
                        let y = if !both && has_ram {
                            bottom + lower + GAP
                        } else {
                            bottom
                        };
                        let list = card(ui, area(page, x, y, lower_w, lower), pad);
                        process_table::show(
                            ui,
                            list,
                            top_cpu,
                            top_ram,
                            logical.len(),
                            ram.map(|v| v.1),
                            by_ram,
                        );
                    }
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
    device_header(ui, cpu_rect, Icon::Cpu, "CPU", brand);
    let freq = mhz.map(|v| format!("{:.2} GHz", v / 1000.));
    summary(
        ui,
        cpu_rect,
        CPU,
        *cpu,
        &[
            ("Temperatura", cpu_temp.map(|v| format!("{v:.0} °C")), TEMP),
            ("Frec. media", freq, TEXT),
        ],
    );
    let y = 64. + summary_height(inner);
    let chart_rect = area(cpu_rect, 0., y, inner, graphs);
    graph_pair(ui, chart_rect, &charts.cpu, &charts.cpu_temp, CPU);
    if logical.is_empty() {
        return;
    }
    let info = area(cpu_rect, 0., y + graphs + 14., inner, 22.);
    label(
        ui,
        area(info, 0., 0., inner * 0.52, 22.),
        "Procesadores lógicos",
        14.,
        TEXT,
    );
    let count = logical.len();
    let counts = physical.map_or_else(
        || format!("{count} lógicos"),
        |p| format!("{p} físicos  ·  {count} lógicos"),
    );
    ui.painter().text(
        info.right_center(),
        egui::Align2::RIGHT_CENTER,
        counts,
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
        if !valid {
            continue;
        }
        label(
            ui,
            area(cell, 0., 0., cell.width(), 16.),
            &format!("L{}  {value:.0}%", i + 1),
            12.,
            MUTED,
        );
        bar(ui, area(cell, 0., 21., cell.width(), 6.), value / 100., CPU);
    }
}

fn gpu_details_start(inner: f32, gpu: &GpuSnapshot) -> f32 {
    let d = gpu.readings;
    let main = d.usage_percent.is_some()
        || d.temperature_c.is_some()
        || d.clock_mhz.is_some()
        || d.memory_clock_mhz.is_some();
    let extras = usize::from(d.power_w.is_some())
        + usize::from(d.fan_rpm.is_some())
        + usize::from(d.memory_gib.is_some() || gpu.total.is_some());
    48. + if main {
        summary_height(inner) + 16.
    } else {
        0.
    } + match extras {
        0 => 0.,
        3 if inner < COMPACT => 116.,
        _ => 68.,
    }
}

fn gpu_panel(ui: &mut Ui, r: Rect, gpu: &GpuSnapshot, charts: &Charts) {
    let inner = r.width();
    let small = inner < COMPACT;
    let data = gpu.readings;
    device_header(
        ui,
        r,
        Icon::Gpu,
        "GPU",
        gpu.name.as_deref().unwrap_or_default(),
    );
    let unit = |n: Option<u32>, u: &str| n.map(|n| format!("{n} {u}"));
    let y = summary(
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
    let vram = data
        .memory_gib
        .map(|(u, t)| format!("{u:.2} / {t:.2} GiB"))
        .or_else(|| gpu.total.map(|t| format!("{t:.2} GiB")));
    let power = data.power_w.map(|v| format!("{v:.1} W"));
    let fields = [
        ("Potencia", power),
        ("Ventilador", unit(data.fan_rpm, "RPM")),
        (
            if data.memory_gib.is_some() {
                "VRAM"
            } else {
                "VRAM total"
            },
            vram,
        ),
    ];
    let n = fields.iter().filter(|f| f.1.is_some()).count();
    for (i, (key, value)) in fields
        .iter()
        .filter_map(|(k, v)| v.as_deref().map(|v| (*k, v)))
        .enumerate()
    {
        let (x, dy, w) = if n == 3 && small && i == 2 {
            (0., 54., inner)
        } else {
            let step = if n == 3 {
                inner * if small { 0.5 } else { 0.30 }
            } else {
                inner / n as f32
            };
            (
                i as f32 * step,
                0.,
                if i == 2 { inner - 2. * step } else { step },
            )
        };
        metric(ui, area(r, x, y + dy, w, 48.), key, value, TEXT);
    }
    let start = gpu_details_start(inner, gpu);
    let Some(series) = charts.gpu(&gpu.pci) else {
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
    let mut start = 42.;
    if let Some((u, t)) = ram {
        label(
            ui,
            area(r, 0., 42., if small { inner } else { inner * 0.53 }, 52.),
            &format!("{u:.1} / {t:.1} GiB"),
            38.,
            TEXT,
        );
        if small {
            start = 100.;
        }
    }
    let x = if small || ram.is_none() {
        0.
    } else {
        inner * 0.54
    };
    let mut offset = x;
    if let Some(pct) = ram_percent(ram) {
        let step = (inner - x) * if available_gib.is_some() { 0.42 } else { 1. };
        metric(
            ui,
            area(r, x, start, step, 48.),
            "Uso",
            &format!("{pct:.0} %"),
            RAM,
        );
        offset += step;
    }
    if let Some(free) = available_gib {
        metric(
            ui,
            area(r, offset, start, inner - offset, 48.),
            "Disponible",
            &format!("{free:.2} GiB"),
            TEXT,
        );
    }
    let chart_y = if ram.is_some() || available_gib.is_some() {
        start + 68.
    } else {
        42.
    };
    series.show(
        ui,
        area(r, 0., chart_y, inner, r.height() - chart_y),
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
    fields: &[(&str, Option<String>, Color32)],
) -> f32 {
    let n = fields.iter().filter(|f| f.1.is_some()).count() + usize::from(usage.is_some());
    if n == 0 {
        return 48.;
    }
    let cols = if r.width() < COMPACT { n.min(2) } else { n };
    let step = r.width() / cols as f32;
    if let Some(v) = usage {
        label(
            ui,
            area(r, 0., 44., step - 6., 54.),
            &format!("{v:.0} %"),
            HERO,
            color,
        );
    }
    let mut i = usize::from(usage.is_some());
    for (key, value, tint) in fields {
        if let Some(value) = value {
            metric(
                ui,
                area(
                    r,
                    (i % cols) as f32 * step,
                    48. + (i / cols) as f32 * 60.,
                    step,
                    48.,
                ),
                key,
                value,
                *tint,
            );
            i += 1;
        }
    }
    64. + summary_height(r.width())
}

fn graph_height(inner: f32, usage: &Series, temp: &Series) -> f32 {
    match (usage.has_data(), temp.has_data()) {
        (false, false) => 0.,
        (true, true) if inner < COMPACT => 304.,
        _ => 162.,
    }
}

fn graph_pair(ui: &mut Ui, r: Rect, usage: &Series, temp: &Series, color: Color32) {
    match (usage.has_data(), temp.has_data()) {
        (false, false) => return,
        (true, false) => return usage.show(ui, r, "Uso", color),
        (false, true) => return temp.show(ui, r, "Temperatura", TEMP),
        _ => {}
    }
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
    fn hides_empty_charts_but_keeps_zero() {
        let mut usage = Series::default();
        let mut temp = Series::default();
        let now = std::time::Instant::now();
        temp.record(now, None);
        assert_eq!(graph_height(320., &usage, &temp), 0.);
        usage.record(now, Some(0.));
        assert_eq!(graph_height(320., &usage, &temp), 162.);
        temp.record(now + std::time::Duration::from_secs(1), Some(40.));
        assert_eq!(graph_height(320., &usage, &temp), 304.);
        temp.record(now + std::time::Duration::from_secs(62), None);
        assert_eq!(graph_height(320., &usage, &temp), 162.);
    }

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
