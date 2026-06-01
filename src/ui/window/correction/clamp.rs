use egui::{Color32, Ui, Window};
use egui_plot::{Bar, BarChart, Plot, VLine};

use crate::{
    state::{
        Action,
        app::AppData,
        command::action::AddCorrection,
        surface::{ClampCorrection, SurfaceSnapshot},
    },
    ui,
};

#[derive(Clone)]
struct ClampHistogram {
    pub min: f32,
    pub max: f32,
    pub bins: Vec<usize>,
    pub total: usize,
    pub bin_width: f32,
}

impl ClampHistogram {
    fn from_surface(surface: &SurfaceSnapshot) -> Self {
        let bin_count = ((surface.data.len() as f32).sqrt() as usize).clamp(32, 256);

        let min = surface.min;
        let max = surface.max;
        let range = (max - min).max(1e-12);

        let bin_width = range / bin_count as f32;

        let mut bins = vec![0usize; bin_count];

        for &h in surface.data.as_ref() {
            let idx = ((h - min) / bin_width) as usize;
            let idx = idx.min(bin_count - 1);
            bins[idx] += 1;
        }

        let total = surface.data.len();

        Self {
            min,
            max,
            bins,
            total,
            bin_width,
        }
    }
}

pub struct ClampCorrectionWindow {
    show: bool,
    clamp_min: f32,
    clamp_max: f32,
    clamp_histogram: Option<ClampHistogram>,
}

impl ClampCorrectionWindow {
    pub fn new() -> Box<dyn ui::Window> {
        Box::new(Self {
            show: false,
            clamp_min: 0.0,
            clamp_max: 0.0,
            clamp_histogram: None,
        })
    }

    fn clamp_stats(&self, hist: &ClampHistogram) -> (usize, usize) {
        let below = hist
            .bins
            .iter()
            .enumerate()
            .map(|(i, count)| {
                let x = hist.min + (i as f32 + 0.5) * hist.bin_width;
                if x < self.clamp_min { *count } else { 0 }
            })
            .sum::<usize>();

        let above = hist
            .bins
            .iter()
            .enumerate()
            .map(|(i, count)| {
                let x = hist.min + (i as f32 + 0.5) * hist.bin_width;
                if x > self.clamp_max { *count } else { 0 }
            })
            .sum::<usize>();

        (below, above)
    }

    fn draw_histogram(&self, ui: &mut Ui, hist: &ClampHistogram) {
        let bars: Vec<Bar> = hist
            .bins
            .iter()
            .enumerate()
            .map(|(i, count)| {
                let x = hist.min as f64 + (i as f64) * hist.bin_width as f64;

                let pct = *count as f64 / hist.total as f64 * 100.0;

                Bar::new(x, pct).width(hist.bin_width as f64 * 0.95)
            })
            .collect();

        Plot::new("clamp_histogram")
            .height(100.0)
            .allow_zoom(true)
            .allow_scroll(false)
            .center_x_axis(true)
            .show(ui, |plot_ui| {
                plot_ui.bar_chart(BarChart::new("Height Distribution", bars));

                plot_ui.vline(VLine::new("Min", self.clamp_min as f64).color(Color32::RED));

                plot_ui.vline(VLine::new("Max", self.clamp_max as f64).color(Color32::GREEN));
            });
    }
}

impl ui::Window for ClampCorrectionWindow {
    fn show_button(&mut self, ui: &mut Ui) {
        if ui.button("Clamp").clicked() {
            ui.close();
            self.clamp_histogram = None;
            self.show = true;
        }
    }

    fn render(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action> {
        let mut action = None;
        if self.show {
            if self.clamp_histogram.is_none() {
                let hist = ClampHistogram::from_surface(&data.current_sample().unwrap().snapshot);
                self.clamp_min = 1.1 * hist.min;
                self.clamp_max = 1.1 * hist.max;
                self.clamp_histogram = Some(hist);
            }
            Window::new("Clamp Parameters")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    if let Some(hist) = &self.clamp_histogram {
                        let (below, above) = self.clamp_stats(hist);
                        let total = hist.total.max(1) as f32;

                        ui.horizontal(|ui| {
                            ui.label(format!("Below clamp: {:.2}%", below as f32 * 100.0 / total));
                            ui.add_space(4.0);
                            ui.label(format!("Above clamp: {:.2}%", above as f32 * 100.0 / total));
                        });

                        self.draw_histogram(ui, hist);
                    }

                    ui.horizontal(|ui| {
                        ui.label("Min:");
                        ui.add(egui::DragValue::new(&mut self.clamp_min));
                        ui.add_space(4.0);
                        ui.label("Max:");
                        ui.add(egui::DragValue::new(&mut self.clamp_max));
                    });

                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            self.show = false;
                            action = Some(Action::Command(Box::new(AddCorrection::new(
                                *data.current_sample_id(),
                                Box::new(ClampCorrection {
                                    min: self.clamp_min,
                                    max: self.clamp_max,
                                }),
                            ))));
                        }

                        if ui.button("Cancel").clicked() {
                            self.show = false;
                        }
                    });
                });
        }
        action
    }
}
