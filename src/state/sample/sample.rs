use crate::state::impact::Impact;
use crate::state::sample::{HeightMapTexture, SampleView};
use crate::state::{DragMode, Gradient, HeightMap, Vector2, Vector3};
use crate::utils::{screen_to_world, world_to_screen};

use egui::{Ui, Vec2};

#[derive(Clone)]
pub struct Sample {
    pub title: String,
    pub labels: Vec<String>,
    pub color: String,
    pub height_map: HeightMap,
    pub texture: HeightMapTexture,
    pub impacts: Vec<Impact>,
    pub view: SampleView,
}

impl Sample {
    pub fn new(
        title: String,
        labels: Vec<String>,
        color: String,
        height_map: HeightMap,
        impacts: Option<Vec<Impact>>,
    ) -> Self {
        Self {
            title,
            labels,
            color,
            texture: HeightMapTexture::from_height_map(height_map.clone()),
            height_map: height_map,
            impacts: impacts.unwrap_or_default(),
            view: SampleView::new(),
        }
    }

    fn add_impact(&mut self, position: Vector2) -> Impact {
        let mut impact = Impact::new(Vector3::new(position.x, position.y, 0.0));
        impact.compute_points_statistics(&self.height_map);
        self.impacts.push(impact);
        impact
    }

    fn get_closest_impact(&self, position: Vector2, threshold: f64) -> Option<Impact> {
        self.impacts
            .iter()
            .map(|impact| {
                (
                    impact,
                    position.distance_squared_to(impact.center.cast_2d()),
                )
            })
            .filter(|(_, dist)| *dist < threshold)
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(impact, _)| impact.clone())
    }

    fn select_or_create(&mut self, position: Vector2, select_distance: f64) -> Impact {
        self.get_closest_impact(position, select_distance)
            .unwrap_or(self.add_impact(position))
    }

    fn start_drag(
        &mut self,
        mouse_position: Vector2,
        impact_index: usize,
        selection_distance: f64,
    ) -> bool {
        let impact = self.impacts.get_mut(impact_index).unwrap();
        let radius_x = impact.radii.x;
        let radius_y = impact.radii.y;

        let offset_modes = [
            (Vector2::new(0.0, 0.0), DragMode::Move),
            (Vector2::new(0.0, -radius_y), DragMode::Top),
            (Vector2::new(0.0, radius_y), DragMode::Bottom),
            (Vector2::new(-radius_x, 0.0), DragMode::Left),
            (Vector2::new(radius_x, 0.0), DragMode::Right),
            (
                Vector2::new(-radius_x, -radius_y),
                DragMode::Top | DragMode::Left,
            ),
            (
                Vector2::new(radius_x, -radius_y),
                DragMode::Top | DragMode::Right,
            ),
            (
                Vector2::new(-radius_x, radius_y),
                DragMode::Bottom | DragMode::Left,
            ),
            (
                Vector2::new(radius_x, radius_y),
                DragMode::Bottom | DragMode::Right,
            ),
            (Vector2::new(0.0, -radius_y - 20.0), DragMode::Rotate),
        ];

        // Find closest handle
        let (closest_pos, selected_mode) = offset_modes
            .iter()
            .map(|(offset, mode)| {
                let rotated = offset.rotate(impact.rotation);
                let pos = impact.center.cast_2d() + rotated;
                (pos, *mode)
            })
            .min_by(|(pos_a, _), (pos_b, _)| {
                let da = mouse_position.distance_squared_to(*pos_a);
                let db = mouse_position.distance_squared_to(*pos_b);
                da.partial_cmp(&db).unwrap()
            })
            .unwrap();

        if mouse_position.distance_squared_to(closest_pos) < selection_distance.powi(2) {
            impact.start_drag(mouse_position, selected_mode);
            return true;
        }

        false
    }

    // Calculate which tiles are visible
    fn get_visible_tiles(&self, pan: Vec2, zoom: f32, screen_size: Vec2) -> Vec<(usize, usize)> {
        let world_tl = screen_to_world(Vec2::ZERO, pan, zoom);
        let world_br = screen_to_world(screen_size, pan, zoom);
        let tile_size = HeightMapTexture::MAX_TEXTURE_SIDE as f64;
        let epsilon = (100.0 / zoom as f64).max(1.0);

        // Calculates first and last tile for each dimention
        let start_x = ((world_tl.x - epsilon) / tile_size).floor().max(0.0) as usize;
        let start_y = ((world_tl.y - epsilon) / tile_size).floor().max(0.0) as usize;
        let end_x = ((world_br.x + epsilon) / tile_size)
            .ceil()
            .min(self.texture.max_tile_x as f64) as usize;
        let end_y = ((world_br.y + epsilon) / tile_size)
            .ceil()
            .min(self.texture.max_tile_y as f64) as usize;

        // Gets all the in-bound tile coordinates
        let mut visible = Vec::with_capacity((end_x - start_x) * (end_y - start_y));
        for x in start_x..end_x {
            for y in start_y..end_y {
                visible.push((x, y));
            }
        }

        visible
    }

    pub fn display_height_map(
        &mut self,
        ui: &mut Ui,
        gradient: Gradient,
        global_min_max: Option<(f64, f64)>,
    ) {
        let visible_tiles =
            self.get_visible_tiles(self.view.pan, self.view.zoom, ui.max_rect().size());
        let max_tile_x = self.texture.max_tile_x;

        // Gets the texture tiles
        if let Some(tiles) = self.texture.get(ui, gradient, global_min_max) {
            // Displays all the visible ones
            for (tile_x, tile_y) in visible_tiles {
                let tile_idx = tile_y * max_tile_x + tile_x;
                if let Some(texture_handle) = &tiles[tile_idx] {
                    // Calculates tile position in world space
                    let world_x = tile_x as f64 * HeightMapTexture::MAX_TEXTURE_SIDE as f64;
                    let world_y = tile_y as f64 * HeightMapTexture::MAX_TEXTURE_SIDE as f64;
                    let screen_pos = world_to_screen(
                        Vector2::new(world_x, world_y),
                        self.view.pan,
                        self.view.zoom,
                    );

                    // Renders with proper size and position
                    ui.painter().image(
                        texture_handle.id(),
                        egui::Rect::from_min_size(
                            screen_pos.to_pos2(),
                            texture_handle.size_vec2() * self.view.zoom,
                        ),
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
            }
        }
    }
}
