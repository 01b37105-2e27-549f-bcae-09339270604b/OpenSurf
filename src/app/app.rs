use eframe::{App, Frame};
use egui::Ui;
use rfd::FileDialog;

use crate::{app::AppState, project::Project};

pub struct OpenSurf {
    project: Project,
    state: AppState,
    views: ViewManager,
    renderer: Renderer,
    history: CommandStack,
}

impl App for OpenSurf {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.process_loading();

        self.menu(ui, frame);

        if let Some(id) = self.state.selected_document {
            let document = self.project.document_mut(id).unwrap();

            let view = self.views.get_mut(id);

            let snapshot = document.snapshot();

            self.renderer
                .draw(ui, snapshot, view, self.state.gradient());
        } else {
            self.draw_empty(ui);
        }
    }
}

impl OpenSurf {
    pub fn process_loading(&self) {
        todo!();
    }

    pub fn menu(&self, ui: &mut Ui, frame: &mut Frame) {
        todo!();
    }

    pub fn draw_empty(&self, ui: &mut Ui) {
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
}
