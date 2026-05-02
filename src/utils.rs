use crate::state::vectors::Vector2;

use egui::Vec2;

// Screen to world coordinates
pub fn screen_to_world(screen_pos: Vec2, pan: Vec2, zoom: f32) -> Vector2 {
    Vector2::new(
        (screen_pos.x / zoom + pan.x) as f64,
        (screen_pos.y / zoom + pan.y) as f64,
    )
}

// World to screen coordinates
pub fn world_to_screen(world_pos: Vector2, pan: Vec2, zoom: f32) -> Vec2 {
    Vec2::new(
        (world_pos.x - pan.x as f64) as f32 * zoom,
        (world_pos.y - pan.y as f64) as f32 * zoom,
    )
}
