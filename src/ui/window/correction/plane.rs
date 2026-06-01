use egui::{Color32, DragValue, Frame, Grid, RichText, Slider, Ui, Window};
use egui_plot::{Legend, Line, Plot, PlotPoints};

use crate::{
    state::{
        Action,
        app::AppData,
        command::action::AddCorrection,
        surface::{PlaneCorrection, SurfaceSnapshot},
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileMode {
    Horizontal,
    Vertical,
    Both,
}

pub struct PlaneCorrectionWindow {
    show: bool,
    auto_plane: bool,
    preview_init: bool,
    slope_x: f32,
    slope_y: f32,
    offset: f32,
    row_preview: usize,
    col_preview: usize,
    profile_mode: ProfileMode,
}

impl PlaneCorrectionWindow {
    pub fn new() -> Box<dyn ui::Window> {
        Box::new(Self {
            show: false,
            auto_plane: false,
            preview_init: false,
            slope_x: 0.0,
            slope_y: 0.0,
            offset: 0.0,
            row_preview: 0,
            col_preview: 0,
            profile_mode: ProfileMode::Horizontal,
        })
    }

    fn draw_plane_preview(&self, ui: &mut Ui, surface: &SurfaceSnapshot) {
        let width = surface.width;
        let height = surface.height;

        if width == 0 || height == 0 {
            return;
        }

        let row = self.row_preview.min(height - 1);
        let col = self.col_preview.min(width - 1);

        let surface_row: PlotPoints = (0..width)
            .map(|x| {
                let idx = row * width + x;

                [x as f64, surface.data[idx] as f64]
            })
            .collect();

        let plane_row: PlotPoints = (0..width)
            .map(|x| {
                let plane = self.slope_x * x as f32 + self.slope_y * row as f32 + self.offset;

                [x as f64, plane as f64]
            })
            .collect();

        let surface_col: PlotPoints = (0..height)
            .map(|y| {
                let idx = y * width + col;
                [y as f64, surface.data[idx] as f64]
            })
            .collect();

        let plane_col: PlotPoints = (0..height)
            .map(|y| {
                let plane = self.slope_x * col as f32 + self.slope_y * y as f32 + self.offset;
                [y as f64, plane as f64]
            })
            .collect();

        Plot::new("plane_preview")
            .height(160.0)
            .legend(Legend::default())
            .allow_zoom(true)
            .show(ui, |plot_ui| match self.profile_mode {
                ProfileMode::Horizontal => {
                    plot_ui.line(Line::new("Surface X", surface_row).color(Color32::LIGHT_RED));
                    plot_ui.line(Line::new("Plane X", plane_row).color(Color32::DARK_RED));
                }
                ProfileMode::Vertical => {
                    plot_ui.line(Line::new("Surface Y", surface_col).color(Color32::LIGHT_GREEN));
                    plot_ui.line(Line::new("Plane Y", plane_col).color(Color32::DARK_GREEN));
                }
                ProfileMode::Both => {
                    plot_ui.line(Line::new("Surface X", surface_row).color(Color32::LIGHT_RED));
                    plot_ui.line(Line::new("Plane X", plane_row).color(Color32::DARK_RED));
                    plot_ui.line(Line::new("Surface Y", surface_col).color(Color32::LIGHT_GREEN));
                    plot_ui.line(Line::new("Plane Y", plane_col).color(Color32::DARK_GREEN));
                }
            });
    }
}

impl ui::Window for PlaneCorrectionWindow {
    fn show_button(&mut self, ui: &mut Ui) {
        if ui.button("Plane").clicked() {
            ui.close();
            self.auto_plane = false;
            self.preview_init = false;
            self.slope_x = 0.0;
            self.slope_y = 0.0;
            self.offset = 0.0;
            self.profile_mode = ProfileMode::Horizontal;
            self.show = true;
        }
    }

    fn render(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action> {
        let mut action = None;
        if self.show {
            if !self.preview_init {
                if let Some(sample) = data.current_sample() {
                    self.row_preview = sample.snapshot.height / 2;
                    self.col_preview = sample.snapshot.width / 2;
                }
                self.preview_init = true;
            }

            Window::new("Plane Parameters")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    section(ui, "Mode", |ui| {
                        ui.checkbox(&mut self.auto_plane, "Auto-compute from surface");

                        ui.horizontal(|ui| {
                            ui.label("Profile:");
                            ui.radio_value(
                                &mut self.profile_mode,
                                ProfileMode::Horizontal,
                                "Horizontal",
                            );
                            ui.radio_value(
                                &mut self.profile_mode,
                                ProfileMode::Vertical,
                                "Vertical",
                            );
                            ui.radio_value(&mut self.profile_mode, ProfileMode::Both, "Both");
                        });
                    });

                    section(ui, "Preview", |ui| {
                        if let Some(sample) = data.current_sample() {
                            self.draw_plane_preview(ui, &sample.snapshot);
                        }
                    });

                    section(ui, "Sampling", |ui| {
                        if let Some(sample) = data.current_sample() {
                            let height = sample.snapshot.height.saturating_sub(1);
                            let width = sample.snapshot.width.saturating_sub(1);

                            match self.profile_mode {
                                ProfileMode::Horizontal => {
                                    ui.horizontal(|ui| {
                                        ui.label("Row:");
                                        ui.add(
                                            Slider::new(&mut self.row_preview, 0..=height)
                                                .drag_value_speed(0.1),
                                        );
                                    });
                                }

                                ProfileMode::Vertical => {
                                    ui.horizontal(|ui| {
                                        ui.label("Column:");
                                        ui.add(
                                            Slider::new(&mut self.col_preview, 0..=width)
                                                .drag_value_speed(0.1),
                                        );
                                    });
                                }

                                ProfileMode::Both => {
                                    ui.horizontal(|ui| {
                                        ui.label("Row:");
                                        ui.add(
                                            Slider::new(&mut self.row_preview, 0..=height)
                                                .drag_value_speed(0.1),
                                        );
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Column:");
                                        ui.add(
                                            Slider::new(&mut self.col_preview, 0..=width)
                                                .drag_value_speed(0.1),
                                        );
                                    });
                                }
                            }
                        }
                    });

                    section(ui, "Plane parameters", |ui| {
                        ui.add_enabled_ui(!self.auto_plane, |ui| {
                            Grid::new("plane_params_grid")
                                .num_columns(2)
                                .spacing([10.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label("Slope X:");
                                    ui.add(
                                        DragValue::new(&mut self.slope_x)
                                            .speed(0.0001)
                                            .fixed_decimals(6),
                                    );
                                    ui.end_row();

                                    ui.label("Slope Y:");
                                    ui.add(
                                        DragValue::new(&mut self.slope_y)
                                            .speed(0.0001)
                                            .fixed_decimals(6),
                                    );
                                    ui.end_row();

                                    ui.label("Offset:");
                                    ui.add(DragValue::new(&mut self.offset).speed(0.1));
                                    ui.end_row();
                                });
                        });

                        if self.auto_plane {
                            ui.label(RichText::new("Auto mode active").color(Color32::GRAY));
                        }
                    });

                    ui.add_space(6.0);
                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            self.show = false;

                            let correction = if self.auto_plane {
                                PlaneCorrection::new(None, None, None)
                            } else {
                                PlaneCorrection::new(
                                    Some(self.slope_x),
                                    Some(self.slope_y),
                                    Some(self.offset),
                                )
                            };

                            action = Some(Action::Command(Box::new(AddCorrection::new(
                                *data.current_sample_id(),
                                Box::new(correction),
                            ))));
                        }

                        if ui.button("Cancel").clicked() {
                            self.show = false;
                            self.auto_plane = false;
                        }
                    });
                });
        }
        action
    }
}
