use egui::{Sense, Ui, Vec2};

#[derive(Clone)]
pub struct SampleView {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for SampleView {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 0.1,
        }
    }
}

impl SampleView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, ui: &mut Ui) {
        let screen_rect = ui.max_rect();
        let response = ui.allocate_rect(screen_rect, Sense::click_and_drag());

        // Zoom with mouse wheel
        if response.hovered() && ui.input(|i| i.smooth_scroll_delta.y != 0.0) {
            let zoom_factor = 1.0 + ui.input(|i| i.smooth_scroll_delta.y * 0.001);
            self.zoom = (self.zoom * zoom_factor).clamp(0.05, 10.0);
        }

        // Pan with mouse drag
        if response.dragged() {
            let delta = response.drag_delta();
            self.pan -= delta / self.zoom;
        }
    }
}
