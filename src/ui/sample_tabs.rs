use crate::state::{Command, DeleteSample, SelectSample, sample::Sample};

use egui::{Button, Color32, RichText, ScrollArea, Ui, Vec2};

pub fn sample_tabs_ui(
    ui: &mut Ui,
    samples: &[Sample],
    selected_index: usize,
) -> Option<Box<dyn Command>> {
    let mut action = None;

    ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
            for (index, sample) in samples.iter().enumerate() {
                let is_selected = index == selected_index;

                let bg_color = if is_selected {
                    Color32::from_rgb(60, 60, 60)
                } else {
                    Color32::from_rgb(40, 40, 40)
                };

                let text_color = if is_selected {
                    Color32::WHITE
                } else {
                    Color32::GRAY
                };

                // Main Tab Button
                let tab_btn = Button::new(RichText::new(&sample.title).color(text_color))
                    .fill(bg_color)
                    .min_size(Vec2::new(80.0, 24.0))
                    .frame(false);

                if ui.add(tab_btn).clicked() {
                    action = Some(Box::new(SelectSample::new(index)) as Box<dyn Command>);
                }

                // Close Button
                if ui.button("×").clicked() {
                    action = Some(Box::new(DeleteSample::new(index)) as Box<dyn Command>);
                }

                // Add a small separator
                if index < samples.len() - 1 {
                    ui.add_space(4.0);
                }
            }
        });
    });

    action
}
