use crate::state::app::AppData;
use crate::state::{Action, Command, LoadSamples};
use crate::ui::{Window, window};

use egui::Ui;
use rfd::FileDialog;

pub struct MenuBar {
    correction_windows: Vec<Box<dyn Window>>,
    view_windows: Vec<Box<dyn Window>>,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            correction_windows: window::correction_windows(),
            view_windows: window::view_windows(),
        }
    }
}

impl MenuBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ui(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action> {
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
                self.view_windows
                    .iter_mut()
                    .for_each(|window| window.show_button(ui, data));
            });
            ui.menu_button("Sample", |ui| {
                ui.menu_button("Correction", |ui| {
                    self.correction_windows
                        .iter_mut()
                        .for_each(|window| window.show_button(ui, data));
                });
            });
            ui.menu_button("Selector", |_ui| {});
            ui.menu_button("Help", |_ui| {});
        });

        for view_window in self.view_windows.iter_mut() {
            action = view_window.render(ui, &data).or(action);
        }

        for correction_window in self.correction_windows.iter_mut() {
            action = correction_window.render(ui, &data).or(action);
        }

        action
    }
}
