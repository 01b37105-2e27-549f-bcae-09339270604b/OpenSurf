use crate::state::app::{AppData, AppView};
use crate::state::command::command_stack::CommandStack;
use crate::state::{Action, Command, LoadSamples};
use crate::ui::status_bar::Message;
use crate::ui::{MenuBar, StatusBar, sample_tabs_ui};

use eframe::{App, Frame, egui};
use egui::{CentralPanel, Panel, Ui, ViewportCommand};
use rfd::FileDialog;

pub struct OpenSurf {
    data: AppData,
    view: AppView,
    history: CommandStack,
    menu_bar: MenuBar,
    status_bar: StatusBar,
}

impl Default for OpenSurf {
    fn default() -> Self {
        Self {
            data: AppData::new(),
            view: AppView::new(),
            history: CommandStack::new(),
            menu_bar: MenuBar::new(),
            status_bar: StatusBar::new(),
        }
    }
}

impl App for OpenSurf {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        if self.data.is_loading() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }

        // Consume newly loaded samples coming from async/background loading
        for result in self.data.new_samples() {
            match result {
                Ok(sample) => {
                    self.data.add_sample(sample);
                    self.status_bar.notify(Message::success("Sample loaded"));
                    ui.ctx().request_repaint();
                }
                Err(e) => self
                    .status_bar
                    .notify(Message::error(&format!("Loading error: {}", e))),
            }
        }

        Panel::top("menu_bar").show_inside(ui, |ui| {
            // Handle actions emitted by the menu bar
            if let Some(action) = self.menu_bar.ui(ui, &self.view, &self.data) {
                // Execute the action and optionally produce a user-facing message
                let message = match action {
                    Action::Quit => {
                        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        None
                    }
                    Action::Undo => self.history.undo(&mut self.data, &mut self.view),
                    Action::Redo => self.history.redo(&mut self.data, &mut self.view),
                    Action::Command(command) => {
                        self.history
                            .execute(command, &mut self.data, &mut self.view)
                    }
                };
                // Forward any message to the status bar
                if let Some(message) = message {
                    self.status_bar.notify(message);
                }
            }
        });

        // Render sample tabs only if samples are available
        if !self.data.samples().is_empty() {
            Panel::top("sample_tabs")
                .default_size(30.0)
                .show_inside(ui, |ui| {
                    // Handle commands emitted by the sample tabs UI
                    if let Some(command) =
                        sample_tabs_ui(ui, self.data.samples(), *self.data.current_sample_id())
                    {
                        // Execute the command and optionally produce a message
                        if let Some(message) =
                            self.history
                                .execute(command, &mut self.data, &mut self.view)
                        {
                            self.status_bar.notify(message);
                        }
                    }
                });
        }

        Panel::bottom("status_bar")
            .default_size(24.0)
            .show_inside(ui, |ui| {
                // Update and render the status bar with latest information
                self.status_bar.update(5);
                self.status_bar
                    .ui(ui, self.data.current_sample_dimensions())
            });

        CentralPanel::default().show_inside(ui, |ui| {
            // Resolve visualization parameters (global min/max and gradient)
            let min_max = self
                .view
                .global_min_max
                .is_enabled()
                .then(|| self.data.global_min_max());
            let gradient = self.data.current_gradient().clone();

            // Display current sample if available, otherwise show empty state UI
            if let Some(sample) = self.data.current_sample_mut() {
                sample.view.update(ui);
                // dbg!(sample.view.pan, sample.view.zoom);
                sample.display_height_map(ui, gradient, min_max);
            } else {
                ui.vertical_centered(|ui| {
                    // Render empty state with actions to load data
                    ui.add_space(ui.available_height() * 0.3);
                    ui.heading("No sample loaded");
                    ui.add_space(8.0);
                    ui.label("Load a file or a folder to begin");
                    ui.add_space(16.0);

                    // Trigger loading a single sample file
                    if ui.button("📄 Load sample").clicked() {
                        let window = FileDialog::new()
                            .set_title("Select File")
                            .add_filter("HeightMap", &["txt", "bin"]);
                        if let Some(path) = window.pick_file() {
                            let command = Box::new(LoadSamples::new(path)) as Box<dyn Command>;
                            // Execute the load command and forward any message
                            if let Some(message) =
                                self.history
                                    .execute(command, &mut self.data, &mut self.view)
                            {
                                self.status_bar.notify(message);
                            }
                        }
                    }

                    ui.add_space(8.0);

                    // Trigger loading all samples from a folder
                    if ui.button("📁 Load folder").clicked() {
                        let window = FileDialog::new().set_title("Select Folder");
                        if let Some(path) = window.pick_folder() {
                            let command = Box::new(LoadSamples::new(path)) as Box<dyn Command>;
                            // Execute the load command and forward any message
                            if let Some(message) =
                                self.history
                                    .execute(command, &mut self.data, &mut self.view)
                            {
                                self.status_bar.notify(message);
                            }
                        }
                    }
                });
            }
        });
    }
}
