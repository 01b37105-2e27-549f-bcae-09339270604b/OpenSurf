use std::sync::Arc;

use egui::{Color32, ComboBox, DragValue, Frame, Grid, RichText, Stroke, Ui, Window};
use egui_plot::{Bar, BarChart, Line, Plot, PlotUi, Polygon, VLine};

use crate::{
    state::{
        Action,
        app::AppData,
        command::AddCorrection,
        surface::{Correction, FilterFunction, FilterType, SurfaceSnapshot},
    },
    ui,
};

fn section(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);

    ui.label(RichText::new(title).strong());

    Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
}

#[derive(Default)]
struct FilterStats {
    below: usize,
    above: usize,
    between: usize,
    total: usize,
}

impl FilterStats {
    fn percentage(&self, count: usize) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            count as f64 / self.total as f64 * 100.0
        }
    }
}

struct FilterHistogram {
    surface: Arc<SurfaceSnapshot>,
    bins: Box<[usize]>,
    bin_width: f32,
}

impl FilterHistogram {
    fn new(surface: Arc<SurfaceSnapshot>) -> Self {
        let min = surface.min;
        let max = surface.max;
        let bin_count = surface.length.isqrt().clamp(32, 1024);
        let bin_width = (max - min).max(1e-12) / bin_count as f32;
        let mut bins = vec![0usize; bin_count].into_boxed_slice();

        surface.data().iter().for_each(|h| {
            let index = (((h - min) / bin_width) as usize).min(bin_count - 1);
            bins[index] += 1
        });

        Self {
            surface,
            bins,
            bin_width,
        }
    }

    fn plot_bars(&self) -> Vec<Bar> {
        let min = self.surface.min as f64;
        let width = self.bin_width as f64;

        self.bins
            .iter()
            .enumerate()
            .map(|(i, &count)| {
                Bar::new(min + (i as f64 + 0.5) * width, count as f64).width(width * 0.95)
            })
            .collect()
    }

    fn statistics(&self, filter: &FilterType) -> FilterStats {
        let mut stats = FilterStats {
            total: self.surface.length,
            ..Default::default()
        };

        for &h in self.surface.data().iter() {
            match filter {
                FilterType::LowPass { max: min } => {
                    if h < *min {
                        stats.below += 1;
                    }
                }
                FilterType::HighPass { min: max } => {
                    if h > *max {
                        stats.above += 1;
                    }
                }
                FilterType::BandPass { min, max } => {
                    if h < *min {
                        stats.below += 1;
                    } else if h > *max {
                        stats.above += 1;
                    } else {
                        stats.between += 1;
                    }
                }
            }
        }

        stats
    }
}

pub struct FilterCorrectionWindow {
    filter_type: FilterType,
    filter_function: FilterFunction,
    histogram: Option<FilterHistogram>,
    show: bool,
}

impl FilterCorrectionWindow {
    pub fn new() -> Box<dyn crate::ui::Window> {
        Box::new(Self {
            filter_type: FilterType::BandPass { min: 0.0, max: 0.0 },
            filter_function: FilterFunction::Hard,
            histogram: None,
            show: false,
        })
    }

    fn draw_histogram(&self, ui: &mut Ui) {
        let Some(histogram) = &self.histogram else {
            return;
        };

        let min_x = histogram.surface.min as f64;
        let max_x = histogram.surface.max as f64;
        let max_y = histogram.bins.iter().copied().max().unwrap_or(0) as f64;

        let filter_min = min_x;
        let filter_max = max_x;

        let red = Color32::from_rgba_unmultiplied(255, 0, 0, 45);
        let green = Color32::from_rgba_unmultiplied(0, 200, 0, 45);

        Plot::new("data_histogram")
            .height(200.0)
            .allow_zoom(true)
            .allow_scroll(false)
            .center_x_axis(true)
            .show(ui, |plot_ui| {
                let shade = |plot_ui: &mut PlotUi<'_>, x1: f64, x2: f64, color: Color32| {
                    let x1 = x1.clamp(min_x, max_x);
                    let x2 = x2.clamp(min_x, max_x);

                    if x1 >= x2 {
                        return;
                    }

                    plot_ui.polygon(
                        Polygon::new(
                            "Filter range",
                            vec![
                                [x1, 0.0],
                                [x2, 0.0],
                                [x2, max_y.max(1.0)],
                                [x1, max_y.max(1.0)],
                            ],
                        )
                        .fill_color(color)
                        .stroke(Stroke::new(0.0_f32, color)),
                    );
                };

                match self.filter_type {
                    FilterType::LowPass { max: min } => {
                        shade(plot_ui, filter_min, min as f64, red);
                    }
                    FilterType::HighPass { min: max } => {
                        shade(plot_ui, max as f64, filter_max, red);
                    }
                    FilterType::BandPass { min, max } => {
                        shade(plot_ui, min as f64, max as f64, green);
                    }
                }

                plot_ui.bar_chart(BarChart::new("Height Distribution", histogram.plot_bars()));

                match self.filter_type {
                    FilterType::LowPass { max: min } => {
                        plot_ui.vline(VLine::new("Min", min as f64).color(Color32::BLUE));
                    }
                    FilterType::HighPass { min: max } => {
                        plot_ui.vline(VLine::new("Max", max as f64).color(Color32::BLUE));
                    }
                    FilterType::BandPass { min, max } => {
                        plot_ui.vline(VLine::new("Min", min as f64).color(Color32::RED));
                        plot_ui.vline(VLine::new("Max", max as f64).color(Color32::GREEN));
                    }
                }
            });
    }

    fn draw_function_preview(&self, ui: &mut Ui) {
        let max_distance = match self.filter_function {
            FilterFunction::Hard => 2.0,
            FilterFunction::Linear { steepness } => ((steepness as f32 / 100.0) * 1.25).max(1.0),
            FilterFunction::Sigmoid {
                steepness,
                midpoint,
            } => {
                let k = steepness as f32 / 100.0;
                if k > 0.0 {
                    (midpoint + 6.0 / k).max(1.0)
                } else {
                    2.0
                }
            }
        } as f64;

        let points: Vec<[f64; 2]> = (0..=100)
            .map(|i| {
                let distance = max_distance * i as f64 / 100.0;
                let d = distance as f32;

                let weight = match self.filter_function {
                    FilterFunction::Hard => 1.0,
                    FilterFunction::Linear { steepness: 0 } => 1.0,
                    FilterFunction::Linear { steepness } => {
                        (d / steepness as f32 / 100.0).clamp(0.0, 1.0)
                    }
                    FilterFunction::Sigmoid { steepness: 0, .. } => 1.0,
                    FilterFunction::Sigmoid {
                        steepness,
                        midpoint,
                    } => {
                        let k = steepness as f32 / 100.0;
                        1.0 / (1.0 + (-(d - midpoint) * k).exp())
                    }
                };

                [distance, weight as f64]
            })
            .collect();

        Plot::new("filter_function_preview")
            .height(180.0)
            .allow_zoom(false)
            .allow_scroll(false)
            .include_x(0.0)
            .include_x(max_distance)
            .include_y(0.0)
            .include_y(1.0)
            .x_axis_label("Distance from threshold")
            .y_axis_label("Correction weight")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("Correction weight", points)
                        .color(Color32::from_rgb(70, 160, 230))
                        .width(2.0),
                );
            });
    }
}

impl ui::Window for FilterCorrectionWindow {
    fn show_button(&mut self, ui: &mut Ui, data: &AppData) {
        if ui.button("Filter").clicked() {
            ui.close();
            if let Some(sample) = data.current_sample() {
                let surface = sample.snapshot.clone();
                self.filter_type = FilterType::BandPass {
                    min: 1.1 * surface.min,
                    max: 1.1 * surface.max,
                };
                self.histogram = Some(FilterHistogram::new(surface));
                self.filter_function = FilterFunction::Hard;
            }
            self.show = true;
        }
    }

    fn render(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action> {
        if !self.show {
            return None;
        }

        let mut action = None;

        Window::new("Filter")
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                section(ui, "Filter", |ui| {
                    // Filter type selector
                    ui.horizontal(|ui| {
                        ui.label("Type:");

                        ComboBox::from_id_salt("filter_type")
                            .selected_text(match self.filter_type {
                                FilterType::LowPass { .. } => "Low pass",
                                FilterType::HighPass { .. } => "High pass",
                                FilterType::BandPass { .. } => "Band pass",
                            })
                            .show_ui(ui, |ui| {
                                let (surface_min, surface_max) = self
                                    .histogram
                                    .as_ref()
                                    .map(|h| (h.surface.min, h.surface.max))
                                    .unwrap_or((0.0, 0.0));

                                ui.selectable_value(
                                    &mut self.filter_type,
                                    FilterType::LowPass { max: surface_min },
                                    "Low pass",
                                );
                                ui.selectable_value(
                                    &mut self.filter_type,
                                    FilterType::HighPass { min: surface_max },
                                    "High pass",
                                );
                                ui.selectable_value(
                                    &mut self.filter_type,
                                    FilterType::BandPass {
                                        min: surface_min,
                                        max: surface_max,
                                    },
                                    "Band pass",
                                );
                            });
                    });

                    // Distribution plot directly below the filter type
                    self.draw_histogram(ui);

                    // Distribution statistics
                    if let Some(histogram) = &self.histogram {
                        let stats = histogram.statistics(&self.filter_type);

                        ui.add_space(4.0);
                        ui.label(RichText::new("Distribution").strong());

                        match self.filter_type {
                            FilterType::LowPass { max } => {
                                ui.label(format!(
                                    "Above threshold: {:.2}% ({} points)",
                                    stats.percentage(stats.above),
                                    stats.above,
                                ));
                                ui.label(format!(
                                    "Within range: {:.2}%",
                                    stats.percentage(stats.total - stats.above),
                                ));
                                let _ = max;
                            }
                            FilterType::HighPass { min } => {
                                ui.label(format!(
                                    "Below threshold: {:.2}% ({} points)",
                                    stats.percentage(stats.below),
                                    stats.below,
                                ));
                                ui.label(format!(
                                    "Within range: {:.2}%",
                                    stats.percentage(stats.total - stats.below),
                                ));
                                let _ = min;
                            }
                            FilterType::BandPass { .. } => {
                                ui.label(format!("Below: {:.2}%", stats.percentage(stats.below),));
                                ui.label(format!(
                                    "Within range: {:.2}% ({} points)",
                                    stats.percentage(stats.between),
                                    stats.between,
                                ));
                                ui.label(format!("Above: {:.2}%", stats.percentage(stats.above),));
                            }
                        }
                    }

                    ui.separator();

                    // Filter threshold controls at the bottom of the section
                    ui.label(RichText::new("Threshold controls").strong());

                    if let Some(histogram) = &self.histogram {
                        let surface_min = histogram.surface.min;
                        let surface_max = histogram.surface.max;

                        Grid::new("filter_threshold_controls")
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| match &mut self.filter_type {
                                FilterType::LowPass { max } => {
                                    ui.label("Maximum height:");
                                    ui.add(
                                        DragValue::new(max)
                                            .range(surface_min..=surface_max)
                                            .speed(histogram.bin_width as f64),
                                    );
                                    ui.end_row();
                                }
                                FilterType::HighPass { min } => {
                                    ui.label("Minimum height:");
                                    ui.add(
                                        DragValue::new(min)
                                            .range(surface_min..=surface_max)
                                            .speed(histogram.bin_width as f64),
                                    );
                                    ui.end_row();
                                }
                                FilterType::BandPass { min, max } => {
                                    ui.label("Minimum height:");
                                    ui.add(
                                        DragValue::new(min)
                                            .range(surface_min..=surface_max)
                                            .speed(histogram.bin_width as f64),
                                    );
                                    ui.end_row();

                                    ui.label("Maximum height:");
                                    ui.add(
                                        DragValue::new(max)
                                            .range(surface_min..=surface_max)
                                            .speed(histogram.bin_width as f64),
                                    );
                                    ui.end_row();

                                    if *min > *max {
                                        std::mem::swap(min, max);
                                    }
                                }
                            });
                    }
                });

                section(ui, "Filter Function", |ui| {
                    // Preview first
                    self.draw_function_preview(ui);

                    ui.separator();

                    // Function selection
                    ui.horizontal(|ui| {
                        ui.label("Function:");

                        ComboBox::from_id_salt("filter_function")
                            .selected_text(match self.filter_function {
                                FilterFunction::Hard => "Hard",
                                FilterFunction::Linear { .. } => "Linear",
                                FilterFunction::Sigmoid { .. } => "Sigmoid",
                            })
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(
                                        matches!(self.filter_function, FilterFunction::Hard),
                                        "Hard",
                                    )
                                    .clicked()
                                {
                                    self.filter_function = FilterFunction::Hard;
                                }

                                if ui
                                    .selectable_label(
                                        matches!(
                                            self.filter_function,
                                            FilterFunction::Linear { .. }
                                        ),
                                        "Linear",
                                    )
                                    .clicked()
                                {
                                    self.filter_function =
                                        FilterFunction::Linear { steepness: 100 };
                                }

                                if ui
                                    .selectable_label(
                                        matches!(
                                            self.filter_function,
                                            FilterFunction::Sigmoid { .. }
                                        ),
                                        "Sigmoid",
                                    )
                                    .clicked()
                                {
                                    self.filter_function = FilterFunction::Sigmoid {
                                        steepness: 100,
                                        midpoint: 1.0,
                                    };
                                }
                            });
                    });

                    // Function-specific parameters
                    match &mut self.filter_function {
                        FilterFunction::Hard => {
                            ui.label("Applies the full correction immediately.");
                        }

                        FilterFunction::Linear { steepness } => {
                            ui.horizontal(|ui| {
                                ui.label("Transition width:");
                                ui.add(DragValue::new(steepness).range(0..=1000).speed(1));
                            });
                            ui.label("A wider transition produces a more gradual correction.");
                        }

                        FilterFunction::Sigmoid {
                            steepness,
                            midpoint,
                        } => {
                            ui.horizontal(|ui| {
                                ui.label("Steepness:");
                                ui.add(DragValue::new(steepness).range(0..=1000).speed(1));
                            });

                            ui.horizontal(|ui| {
                                ui.label("Midpoint:");
                                ui.add(
                                    DragValue::new(midpoint).speed(
                                        self.histogram
                                            .as_ref()
                                            .map(|h| h.bin_width as f64)
                                            .unwrap_or(0.01),
                                    ),
                                );
                            });

                            ui.label(
                                "Midpoint is the distance where the correction weight is 50%.",
                            );
                        }
                    }
                });

                ui.add_space(6.0);
                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        action = Some(Action::Command(Box::new(AddCorrection::new(
                            *data.current_sample_id(),
                            Correction::filter_correction(self.filter_type, self.filter_function),
                        ))));
                        self.show = false;
                    }

                    if ui.button("Cancel").clicked() {
                        self.show = false;
                    }
                });
            });

        action
    }
}
