use egui::{Align, Color32, Layout, RichText, Ui};
use std::time::Instant;

use crate::{state::app::AppData, utils::screen_to_world};

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Info(String),
    Success(String),
    Error(String),
}

impl Message {
    pub fn info<S: Into<String>>(s: S) -> Self {
        Message::Info(s.into())
    }

    pub fn success<S: Into<String>>(s: S) -> Self {
        Message::Success(s.into())
    }

    pub fn error<S: Into<String>>(s: S) -> Self {
        Message::Error(s.into())
    }
}

pub struct StatusBar {
    message: Option<Message>,
    timestamp: Option<Instant>,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self {
            message: None,
            timestamp: None,
        }
    }
}

impl StatusBar {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a new status message
    pub fn notify(&mut self, message: Message) {
        self.message = Some(message);
        self.timestamp = Some(Instant::now());
    }

    /// Called on every frame to handle auto-clearing
    pub fn update(&mut self, ttl: u64) {
        if let (Some(timestamp), Some(Message::Success(_))) = (self.timestamp, &self.message) {
            if timestamp.elapsed().as_secs() >= ttl {
                self.message = None;
                self.timestamp = None;
            }
        }
    }

    /// Renders the status bar at the bottom of the UI.
    pub fn ui(&mut self, ui: &mut Ui, data: &AppData) {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if let Some(dim) = data.current_surface_snapshot() {
                ui.label(
                    RichText::new(&format!("{}x{}px", dim.width, dim.height))
                        .small()
                        .color(Color32::GRAY),
                );

                ui.add_space(4.0);

                ui.label(
                    RichText::new(&format!("rng[{:.2}<>{:.2}]", dim.min, dim.max))
                        .small()
                        .color(Color32::GRAY),
                );

                if let (Some(sample), Some(pointer)) =
                    (data.current_sample(), ui.ctx().pointer_hover_pos())
                {
                    let view = sample.view();
                    let pos = screen_to_world(pointer.to_vec2(), view.pan, view.zoom);

                    ui.add_space(4.0);

                    let x = pos.x.floor() as isize;
                    let y = pos.y.floor() as isize;

                    let text =
                        if x >= 0 && y >= 0 && x < dim.width as isize && y < dim.height as isize {
                            let depth = sample.snapshot.value(x as usize, y as usize);
                            format!(
                                "pos(x={}, y={}, z={:.2})",
                                pos.x as usize, pos.y as usize, depth
                            )
                        } else {
                            format!("pos(x={}, y={}, z=—)", pos.x as usize, pos.y as usize)
                        };

                    ui.label(RichText::new(text).small().color(Color32::GRAY));
                }

                ui.add_space(2.0);
            }
            if let Some(message) = &self.message {
                let (text, color) = match message {
                    Message::Success(text) => (text, Color32::GREEN),
                    Message::Error(text) => (text, Color32::RED),
                    Message::Info(text) => (text, Color32::WHITE),
                };

                ui.label(RichText::new(text).small().color(color));

                if ui.button("x").clicked() {
                    self.message = None;
                    self.timestamp = None;
                }
            } else {
                ui.label(RichText::new("Ready").small().color(Color32::GRAY));
            }
        });
    }
}
