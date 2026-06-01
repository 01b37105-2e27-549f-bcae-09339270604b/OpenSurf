use egui::Ui;

use crate::{
    state::{Action, app::AppData},
    ui::window::correction::{ClampCorrectionWindow, PlaneCorrectionWindow},
};

pub trait Window {
    fn show_button(&mut self, ui: &mut Ui);
    fn render(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action>;
}

pub fn correction_windows() -> Vec<Box<dyn Window>> {
    vec![ClampCorrectionWindow::new(), PlaneCorrectionWindow::new()]
}
