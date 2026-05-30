use crate::state::app::{AppData, AppView};
use crate::state::command::action::{AddCorrection, SelectGradient, ToggleGlobalMinMax};
use crate::state::surface::{
    ClampCorrection, PlaneCorrection, ReferenceMode, ZReferenceCorrection,
};
use crate::state::{Action, Command, LoadSamples};

use egui::Ui;
use rfd::FileDialog;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZReferenceUiMode {
    Manual,
    Mean,
    MidRange,
    Min,
}

pub struct MenuBar {
    show_clamp_window: bool,
    show_plane_window: bool,
    clamp_min: f32,
    clamp_max: f32,
    auto_plane: bool,
    slope_x: f32,
    slope_y: f32,
    offset: f32,
    z_reference_mode: ZReferenceUiMode,
    z_offset: f32,
    show_z_reference_window: bool,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            show_clamp_window: false,
            show_plane_window: false,
            clamp_min: -100.0,
            clamp_max: 100.0,
            auto_plane: true,
            slope_x: -100.0,
            slope_y: 100.0,
            offset: 0.0,
            z_reference_mode: ZReferenceUiMode::Mean,
            z_offset: 0.0,
            show_z_reference_window: false,
        }
    }
}

impl MenuBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ui(&mut self, ui: &mut Ui, view: &AppView, data: &AppData) -> Option<Action> {
        let mut action = None;
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Undo").clicked() {
                    ui.close();
                    action = Some(Action::Undo);
                }
                if ui.button("Redo").clicked() {
                    ui.close();
                    action = Some(Action::Redo);
                }
                ui.separator();
                if ui.button("Open Sample").clicked() {
                    let window = FileDialog::new()
                        .set_title("Select File")
                        .add_filter("HeightMap", &["txt", "bin"]);
                    ui.close();
                    if let Some(path) = window.pick_file() {
                        action = Some(Action::Command(
                            Box::new(LoadSamples::new(path)) as Box<dyn Command>
                        ));
                    }
                }
                if ui.button("Open Folder").clicked() {
                    let window = FileDialog::new().set_title("Select Folder");
                    ui.close();
                    if let Some(path) = window.pick_folder() {
                        action = Some(Action::Command(
                            Box::new(LoadSamples::new(path)) as Box<dyn Command>
                        ));
                    }
                }
                ui.separator();
                if ui.button("Save").clicked() {
                    ui.close();
                }
                if ui.button("Quit").clicked() {
                    ui.close();
                    action = Some(Action::Quit);
                }
            });
            ui.menu_button("View", |ui| {
                ui.menu_button("Color Map", |ui| {
                    if ui
                        .selectable_label(view.global_min_max.is_enabled(), "Global min/max")
                        .clicked()
                    {
                        ui.close();
                        action = Some(Action::Command(Box::new(ToggleGlobalMinMax::new())));
                    }
                    ui.menu_button("Gradient", |ui| {
                        let current = *data.current_gradient_id();
                        for (index, grad) in data.gradients().iter().enumerate() {
                            let selected = index == current;
                            if ui.selectable_label(selected, grad.name()).clicked() {
                                ui.close();
                                action =
                                    Some(Action::Command(Box::new(SelectGradient::new(index))));
                            }
                        }
                    });
                });
                ui.menu_button("Toggle", |ui| {
                    if ui.button("Color Scale").clicked() {
                        ui.close();
                    }
                    if ui.button("µm Graduations").clicked() {
                        ui.close();
                    }
                    if ui.button("Depths").clicked() {
                        ui.close();
                    }
                    if ui.button("Peaks").clicked() {
                        ui.close();
                    }
                });
            });
            ui.menu_button("Sample", |ui| {
                ui.menu_button("Correction", |ui| {
                    if ui.button("Clamp").clicked() {
                        ui.close();
                        self.show_clamp_window = true;
                    }
                    if ui.button("Plane").clicked() {
                        ui.close();
                        self.show_plane_window = true;
                    }
                    if ui.button("Z Reference").clicked() {
                        ui.close();
                        self.show_z_reference_window = true;
                    }
                });
            });
            ui.menu_button("Selector", |ui| {});
            ui.menu_button("Help", |ui| {});
        });

        if self.show_clamp_window {
            egui::Window::new("Clamp Parameters")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Min:");
                        ui.add(egui::DragValue::new(&mut self.clamp_min));
                        ui.label("Max:");
                        ui.add(egui::DragValue::new(&mut self.clamp_max));
                    });

                    if ui.button("Apply").clicked() {
                        self.show_clamp_window = false;
                        action = Some(Action::Command(Box::new(AddCorrection::new(
                            *data.current_sample_id(),
                            Box::new(ClampCorrection {
                                min: self.clamp_min,
                                max: self.clamp_max,
                            }),
                        ))));
                    }

                    if ui.button("Cancel").clicked() {
                        self.show_clamp_window = false;
                    }
                });
        }

        if self.show_plane_window {
            egui::Window::new("Plane Parameters")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.checkbox(&mut self.auto_plane, "Auto-compute from surface");

                    ui.add_enabled_ui(!self.auto_plane, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Slope X:");
                            ui.add(egui::DragValue::new(&mut self.slope_x));

                            ui.label("Slope Y:");
                            ui.add(egui::DragValue::new(&mut self.slope_y));
                        });

                        ui.horizontal(|ui| {
                            ui.label("Offset:");
                            ui.add(egui::DragValue::new(&mut self.offset));
                        });
                    });

                    if ui.button("Apply").clicked() {
                        self.show_plane_window = false;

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
                        self.show_plane_window = false;
                        self.auto_plane = false;
                    }
                });
        }

        if self.show_z_reference_window {
            egui::Window::new("Z Reference")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.radio_value(
                        &mut self.z_reference_mode,
                        ZReferenceUiMode::Manual,
                        "Manual Offset",
                    );

                    ui.radio_value(
                        &mut self.z_reference_mode,
                        ZReferenceUiMode::Mean,
                        "Bring Mean to Zero",
                    );

                    ui.radio_value(
                        &mut self.z_reference_mode,
                        ZReferenceUiMode::MidRange,
                        "Bring Mid-Range to Zero",
                    );

                    ui.radio_value(
                        &mut self.z_reference_mode,
                        ZReferenceUiMode::Min,
                        "Bring Minimum to Zero",
                    );

                    ui.separator();

                    ui.add_enabled_ui(
                        matches!(self.z_reference_mode, ZReferenceUiMode::Manual),
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Offset:");
                                ui.add(egui::DragValue::new(&mut self.z_offset));
                            });
                        },
                    );

                    ui.separator();

                    if ui.button("Apply").clicked() {
                        self.show_z_reference_window = false;

                        let correction = match self.z_reference_mode {
                            ZReferenceUiMode::Manual => {
                                ZReferenceCorrection::new(ReferenceMode::Manual(self.z_offset))
                            }
                            ZReferenceUiMode::Mean => {
                                ZReferenceCorrection::new(ReferenceMode::Mean)
                            }
                            ZReferenceUiMode::MidRange => {
                                ZReferenceCorrection::new(ReferenceMode::MidRange)
                            }
                            ZReferenceUiMode::Min => ZReferenceCorrection::new(ReferenceMode::Min),
                        };

                        action = Some(Action::Command(Box::new(AddCorrection::new(
                            *data.current_sample_id(),
                            Box::new(correction),
                        ))));
                    }

                    if ui.button("Cancel").clicked() {
                        self.show_z_reference_window = false;
                    }
                });
        }

        action
    }
}
