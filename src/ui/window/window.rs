use egui::Ui;

use crate::{
    state::{Action, app::AppData},
    ui::window::{
        correction::{FilterCorrectionWindow, PlaneCorrectionWindow},
        view::ColorMapWindow,
    },
};

pub trait Window {
    fn show_button(&mut self, ui: &mut Ui, data: &AppData);
    fn render(&mut self, ui: &mut Ui, data: &AppData) -> Option<Action>;
}

pub fn view_windows() -> Vec<Box<dyn Window>> {
    vec![ColorMapWindow::new()]
}

pub fn correction_windows() -> Vec<Box<dyn Window>> {
    vec![FilterCorrectionWindow::new(), PlaneCorrectionWindow::new()]
}
