use crate::state::app::{AppData, AppView};
use crate::state::command::action::{SelectGradient, ToggleGlobalMinMax};
use crate::state::{Action, Command, LoadSamples};
use crate::ui::{Window, window};

use egui::Ui;
use rfd::FileDialog;

pub struct MenuBar {
    correction_windows: Vec<Box<dyn Window>>,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            correction_windows: window::correction_windows(),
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
                    self.correction_windows
                        .iter_mut()
                        .for_each(|window| window.show_button(ui));
                });
            });
            ui.menu_button("Selector", |_ui| {});
            ui.menu_button("Help", |_ui| {});
        });

        for correction_window in self.correction_windows.iter_mut() {
            action = correction_window.render(ui, &data).or(action);
        }

        action
    }
}
