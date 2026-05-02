use crate::state::app::{AppData, AppView};
use crate::state::command::action::ToggleGlobalMinMax;
use crate::state::{Action, Command, LoadSamples};

use egui::Ui;
use rfd::FileDialog;

pub struct MenuBar {
    modules: Vec<String>,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            modules: Vec::new(),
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
                                // action = Some(
                                //     DataSelectAction::Gradient {
                                //         old_index: current,
                                //         new_index: index,
                                //     }
                                //     .wrap(),
                                // );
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
                    ui.menu_button("Fitting", |ui| {
                        if ui.button("Plain").clicked() {
                            ui.close();
                            // action = Some(SampleTransformAction::PlaneFitting.wrap());
                        }
                        if ui.button("Parapoloid").clicked() {
                            ui.close();
                            // action = Some(SampleTransformAction::ParaboloidFitting.wrap());
                        }
                    });
                });
            });
            ui.menu_button("Selector", |ui| {});
            ui.menu_button("Help", |ui| {});
        });
        action
    }
}
