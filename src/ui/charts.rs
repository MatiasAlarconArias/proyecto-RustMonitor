use crate::models::history::{History, LIMIT, Sample, WINDOW};
use egui_plot::{GridMark, Line, Plot, PlotPoint, Points};
use std::time::Instant;

pub struct Series {
    points: Vec<PlotPoint>,
    starts: Vec<usize>,
}

impl Default for Series {
    fn default() -> Self {
        Self {
            points: Vec::with_capacity(LIMIT),
            starts: Vec::with_capacity(LIMIT),
        }
    }
}

impl Series {
    fn refresh(&mut self, history: &History, now: Instant, value: fn(&Sample) -> Option<f32>) {
        self.points.clear();
        self.starts.clear();
        let mut previous = None;
        for sample in history.samples() {
            let Some(y) = value(sample) else {
                previous = None;
                continue;
            };
            // El servicio toma una muestra por segundo. Cortar la curva si falta un ciclo.
            if previous.is_none_or(|at| sample.at.duration_since(at).as_secs() >= 2) {
                self.starts.push(self.points.len());
            }
            self.points
                .push(PlotPoint::new(-(now - sample.at).as_secs_f64(), y));
            previous = Some(sample.at);
        }
    }

    pub fn show(&self, ui: &mut egui::Ui, name: &str, color: egui::Color32) {
        Plot::new(name)
            .height(108.0)
            .default_x_bounds(-WINDOW.as_secs_f64(), 0.0)
            .default_y_bounds(0.0, 100.0)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_drag(false)
            .allow_axis_zoom_drag(false)
            .allow_boxed_zoom(false)
            .show_background(false)
            .show_crosshair(false)
            .show_x(false)
            .show_y(false)
            .x_grid_spacer(|_| {
                (-3..=0)
                    .map(|i| GridMark {
                        value: WINDOW.as_secs_f64() * i as f64 / 3.,
                        step_size: WINDOW.as_secs_f64() / 3.,
                    })
                    .collect()
            })
            .y_grid_spacer(|_| {
                [0., 50., 100.]
                    .map(|value| GridMark {
                        value,
                        step_size: 50.,
                    })
                    .to_vec()
            })
            .x_axis_formatter(|mark, _| format!("{:.0}s", mark.value))
            .y_axis_formatter(|mark, _| format!("{:.0}%    ", mark.value))
            .show(ui, |plot| {
                for (i, &start) in self.starts.iter().enumerate() {
                    let end = self.starts.get(i + 1).copied().unwrap_or(self.points.len());
                    let slice = &self.points[start..end];
                    if slice.len() == 1 {
                        plot.points(Points::new("", slice).color(color).radius(2.0));
                    } else {
                        plot.line(Line::new("", slice).color(color).width(2.0));
                    }
                }
            });
    }
}

#[derive(Default)]
pub struct Charts {
    history: History,
    pub cpu: Series,
    pub ram: Series,
}

impl Charts {
    pub fn record(&mut self, sample: Sample) {
        let now = sample.at;
        if self.history.push(sample) {
            self.cpu.refresh(&self.history, now, |s| s.cpu);
            self.ram.refresh(&self.history, now, |s| s.ram);
        }
    }
}

#[test]
fn breaks_lines_on_missing_values_and_skipped_ticks() {
    let mut charts = Charts::default();
    let now = Instant::now();
    for i in [0, 1, 2, 4, 5] {
        charts.record(Sample {
            at: now + std::time::Duration::from_secs(i),
            cpu: (i != 1).then_some(10.),
            ram: Some(20.),
        });
    }
    assert_eq!(charts.cpu.starts, [0, 1, 2]);
    assert_eq!(charts.ram.starts, [0, 3]);
    assert_eq!(charts.cpu.points.len(), 4);
    assert_eq!(charts.cpu.points[0].x, -5.);
    assert_eq!(charts.cpu.points[3].x, 0.);
}
