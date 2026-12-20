use super::theme::*;
use crate::models::history::{History, LIMIT, Sample, WINDOW};
use egui::{Color32, Rect, Stroke, Ui, UiBuilder};
use egui_plot::{Line, Plot, PlotPoint, Points};
use std::time::Instant;

pub struct Series {
    history: History,
    points: Vec<PlotPoint>,
    starts: Vec<usize>,
}

impl Default for Series {
    fn default() -> Self {
        Self {
            history: History::default(),
            points: Vec::with_capacity(LIMIT),
            starts: Vec::with_capacity(LIMIT),
        }
    }
}

impl Series {
    pub fn record(&mut self, now: Instant, value: Option<f32>) {
        self.record_interval(now, value, 2);
    }

    pub fn record_interval(&mut self, now: Instant, value: Option<f32>, gap_seconds: u64) {
        if !self.history.push(Sample { at: now, value }) {
            return;
        }
        self.points.clear();
        self.starts.clear();
        let mut previous = None;
        for sample in self.history.samples() {
            let Some(y) = sample.value else {
                previous = None;
                continue;
            };
            // Cortar la curva si falta un ciclo.
            if previous.is_none_or(|at| sample.at.duration_since(at).as_secs() >= gap_seconds) {
                self.starts.push(self.points.len());
            }
            self.points
                .push(PlotPoint::new(-(now - sample.at).as_secs_f64(), y));
            previous = Some(sample.at);
        }
    }

    pub fn show(&self, ui: &mut Ui, rect: Rect, name: &str, color: Color32) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let temp = color == TEMP;
        let unit = if temp { "°C" } else { "%" };
        let mut low = if temp { 20.0_f64 } else { 0. };
        let mut high = 100.0_f64;
        if temp {
            for point in &self.points {
                low = low.min((point.y / 20.).floor() * 20.);
                high = high.max((point.y / 20.).ceil() * 20.);
            }
        }
        let graph = area(rect, 47., 32., rect.width() - 50., rect.height() - 58.);
        label(ui, area(rect, 0., 0., rect.width(), 20.), name, 15., TEXT);
        for i in 0..=4 {
            let k = i as f32 / 4.;
            let y = graph.bottom() - graph.height() * k;
            let x = graph.left() + graph.width() * k;
            ui.painter()
                .hline(graph.x_range(), y, Stroke::new(1., GRID));
            ui.painter()
                .vline(x, graph.y_range(), Stroke::new(1., GRID));
            let value = low + (high - low) * f64::from(k);
            ui.painter().text(
                egui::pos2(graph.left() - 7., y),
                egui::Align2::RIGHT_CENTER,
                format!("{value:.0} {unit}"),
                egui::FontId::proportional(12.),
                MUTED,
            );
        }
        label(
            ui,
            area(rect, rect.width() - 77., rect.height() - 17., 77., 17.),
            "Últimos 60 s",
            12.,
            MUTED,
        );
        if self.points.is_empty() {
            ui.painter().text(
                graph.center(),
                egui::Align2::CENTER_CENTER,
                "N/D",
                egui::FontId::proportional(14.),
                MUTED,
            );
            return;
        }
        let ui = &mut ui.new_child(UiBuilder::new().id_salt(name).max_rect(graph));
        Plot::new((name, low.to_bits(), high.to_bits()))
            .width(graph.width())
            .height(graph.height())
            .min_size(egui::Vec2::ZERO)
            .default_x_bounds(-WINDOW.as_secs_f64(), 0.)
            .default_y_bounds(low, high)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_drag(false)
            .allow_double_click_reset(false)
            .allow_axis_zoom_drag(false)
            .allow_boxed_zoom(false)
            .show_background(false)
            .show_crosshair(false)
            .show_axes(false)
            .show_grid(false)
            .show_x(false)
            .show_y(false)
            .show(ui, |plot| {
                for (i, &start) in self.starts.iter().enumerate() {
                    let end = self.starts.get(i + 1).copied().unwrap_or(self.points.len());
                    let slice = &self.points[start..end];
                    if slice.len() == 1 {
                        plot.points(Points::new("", slice).color(color).radius(2.0));
                    } else {
                        plot.line(
                            Line::new("", slice)
                                .color(color)
                                .width(CURVE)
                                .fill(low as f32)
                                .fill_alpha(FILL),
                        );
                    }
                }
            });
    }
}

#[derive(Default)]
pub struct GpuCharts {
    pub usage: Series,
    pub temperature: Series,
}

#[derive(Default)]
pub struct Charts {
    pub cpu_temp: Series,
    pub cpu: Series,
    pub ram: Series,
    gpus: std::collections::HashMap<sysinfo::PCI, GpuCharts>,
}

impl Charts {
    pub fn record_gpus<'a>(
        &mut self,
        at: Instant,
        readings: impl Iterator<Item = (&'a sysinfo::PCI, Option<u32>, Option<u32>)>,
    ) {
        for (pci, usage, temperature) in readings {
            let charts = self.gpus.entry(pci.clone()).or_default();
            charts.usage.record(at, usage.map(|v| v as f32));
            charts.temperature.record(at, temperature.map(|v| v as f32));
        }
        self.gpus.retain(|_, series| {
            series
                .usage
                .history
                .samples()
                .next_back()
                .is_some_and(|s| s.at >= at)
        });
    }

    pub fn gpu(&self, pci: &sysinfo::PCI) -> Option<&GpuCharts> {
        self.gpus.get(pci)
    }
}

#[test]
fn gpu_history_follows_pci_and_preserves_gaps() {
    let mut charts = Charts::default();
    let a = "0000:01:00.0".parse().unwrap();
    let b = "0000:02:00.0".parse().unwrap();
    let t = Instant::now();
    charts.record_gpus(
        t,
        [(&a, Some(0), Some(42)), (&b, Some(90), None)].into_iter(),
    );
    charts.record_gpus(
        t + std::time::Duration::from_secs(1),
        [(&b, Some(80), None), (&a, None, None)].into_iter(),
    );
    assert_eq!(charts.gpu(&b).unwrap().usage.points[1].y, 80.0);
    charts.record_gpus(
        t + std::time::Duration::from_secs(2),
        [(&a, Some(100), Some(56))].into_iter(),
    );
    assert!(charts.gpu(&b).is_none());
    let gpu = charts.gpu(&a).unwrap();
    assert_eq!(gpu.temperature.starts, [0, 1]);
    assert_eq!(gpu.temperature.points[1].y, 56.);
    let series = &gpu.usage;
    assert_eq!(series.starts, [0, 1]);
    assert_eq!(series.points[0].y, 0.);
    assert_eq!(series.points[1].y, 100.);
}

#[test]
fn breaks_lines_on_missing_values_and_skipped_ticks() {
    let mut charts = Charts::default();
    let now = Instant::now();
    for i in [0, 1, 2, 4, 5] {
        let at = now + std::time::Duration::from_secs(i);
        charts.cpu.record(at, (i != 1).then_some(10.));
        charts.ram.record(at, Some(20.));
    }
    assert_eq!(charts.cpu.starts, [0, 1, 2]);
    assert_eq!(charts.ram.starts, [0, 3]);
    assert_eq!(charts.cpu.points.len(), 4);
    assert_eq!(charts.cpu.points[0].x, -5.);
    assert_eq!(charts.cpu.points[3].x, 0.);
}
