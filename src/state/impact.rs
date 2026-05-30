use crate::state::drag::{DragMode, DragState};
use crate::state::surface::SurfaceSnapshot;
use crate::state::vectors::{Vector2, Vector3};

use rayon::prelude::*;
use std::f32::consts::PI;

#[derive(Clone, Copy)]
pub struct Impact {
    pub center: Vector3,
    pub radii: Vector2,
    pub thickness: usize,
    pub rotation: f32,

    pub trough: Option<Vector3>,
    pub peak: Option<Vector3>,

    drag_state: Option<DragState>,
    drag_mode: DragMode,
}

impl Impact {
    pub fn new(center: Vector3) -> Self {
        Self {
            center,
            radii: Vector2::new(40.0, 40.0),
            thickness: 0,
            rotation: 0.0,
            trough: None,
            peak: None,
            drag_state: None,
            drag_mode: DragMode::None,
        }
    }

    fn is_in_bound(&self, height_map_shape: Vector2) -> bool {
        self.radii.x <= self.center.x
            && self.center.x < (height_map_shape.y - self.radii.x)
            && self.radii.y <= self.center.y
            && self.center.y < (height_map_shape.x - self.radii.y)
    }

    fn adjust_radius_and_center(delta: f32, radius: f32, min_radius: f32) -> (f32, f32) {
        let proposed = radius + delta;
        let clipped = proposed.max(min_radius);
        let offset = delta - (clipped - radius);
        (clipped, offset)
    }

    pub fn start_drag(&mut self, mouse_pos: Vector2, drag_mode: DragMode) {
        self.drag_state = Some(DragState {
            start_mouse: mouse_pos,
            initial_center: Vector2::new(self.center.x, self.center.y),
            initial_radii: self.radii,
            initial_rotation: self.rotation,
        });
        self.drag_mode = drag_mode;
    }

    fn stop_drag(&mut self) {
        self.drag_state = None;
        self.drag_mode = DragMode::None;
    }

    fn drag_to(&mut self, impact: Impact) {
        self.center = impact.center;
        self.radii = impact.radii;
        self.thickness = impact.thickness;
        self.rotation = impact.rotation;
    }

    fn compute_drag(&mut self, current_mouse: Vector2, height_map_shape: Vector2) {
        let drag_state = &self.drag_state.unwrap();

        let start_mouse = drag_state.start_mouse;
        let initial_center = drag_state.initial_center;
        let initial_radii = drag_state.initial_radii;
        let initial_rotation = drag_state.initial_rotation;

        let center_to_start = start_mouse - initial_center;
        let center_to_current = current_mouse - initial_center;

        // Rotation
        if self.drag_mode == DragMode::Rotate {
            self.rotation =
                (center_to_start.angle_to(&center_to_current) + initial_rotation) % 360.0;
            return;
        }

        // Simple displacement (Move)
        if self.drag_mode == DragMode::Move {
            let delta = current_mouse - start_mouse;
            let new_center = initial_center + delta;
            if self.is_in_bound(height_map_shape) {
                self.center = Vector3::new(new_center.x, new_center.y, self.center.z);
            }
            return;
        }

        // Convert mouse movement to ellipse's local space
        let start_local = (start_mouse - initial_center).rotate(-initial_rotation);
        let current_local = (current_mouse - initial_center).rotate(-initial_rotation);
        let delta = current_local - start_local;

        let half_dx = delta.x / 2.0;
        let half_dy = delta.y / 2.0;

        let mut new_radius_x = initial_radii.x;
        let mut new_radius_y = initial_radii.y;
        let mut new_center_x = initial_center.x;
        let mut new_center_y = initial_center.y;

        const MIN_IMPACT_RADIUS: f32 = 5.0;

        if self.drag_mode.contains(DragMode::Left) {
            let (r, offset) =
                Impact::adjust_radius_and_center(-half_dx, new_radius_x, MIN_IMPACT_RADIUS);
            new_radius_x = r;
            new_center_x += half_dx + offset;
        }

        if self.drag_mode.contains(DragMode::Right) {
            let (r, offset) =
                Impact::adjust_radius_and_center(half_dx, new_radius_x, MIN_IMPACT_RADIUS);
            new_radius_x = r;
            new_center_x += half_dx - offset;
        }

        if self.drag_mode.contains(DragMode::Top) {
            let (r, offset) =
                Impact::adjust_radius_and_center(-half_dy, new_radius_y, MIN_IMPACT_RADIUS);
            new_radius_y = r;
            new_center_y += half_dy + offset;
        }

        if self.drag_mode.contains(DragMode::Bottom) {
            let (r, offset) =
                Impact::adjust_radius_and_center(half_dy, new_radius_y, MIN_IMPACT_RADIUS);
            new_radius_y = r;
            new_center_y += half_dy - offset;
        }

        let rotated_center = (Vector2::new(new_center_x, new_center_y) - initial_center)
            .rotate(initial_rotation)
            + initial_center;

        if self.is_in_bound(height_map_shape) {
            self.center = Vector3::new(rotated_center.x, rotated_center.y, self.center.z);
            self.radii = Vector2::new(new_radius_x, new_radius_y);
        }
    }

    pub fn compute_points_statistics(&mut self, surface: &SurfaceSnapshot) {
        let angle_rad = -self.rotation * PI / 180.0;

        let min_x = (self.center.x - self.radii.x).max(0.0).floor() as usize;
        let max_x = ((self.center.x + self.radii.x).ceil() as usize).min(surface.width - 1);
        let min_y = (self.center.y - self.radii.y).max(0.0).floor() as usize;
        let max_y = ((self.center.y + self.radii.y).ceil() as usize).min(surface.height - 1);

        let cos_a = angle_rad.cos();
        let sin_a = angle_rad.sin();

        let cx = self.center.x;
        let cy = self.center.y;
        let rx2 = self.radii.x * self.radii.x;
        let ry2 = self.radii.y * self.radii.y;
        let inv_rx2 = 1.0 / rx2;
        let inv_ry2 = 1.0 / ry2;

        // Closure to check if a point is in the ellipse
        let in_ellipse = |x: f32, y: f32| {
            let dx = x - cx;
            let dy = y - cy;

            let a = dx * cos_a - dy * sin_a;
            let b = dx * sin_a + dy * cos_a;

            (a * a) * inv_rx2 + (b * b) * inv_ry2 <= 1.0
        };

        // Parallel fold to calculate trough et peak
        let (trough_opt, peak_opt) = (min_y..=max_y)
            .into_par_iter()
            .map(|y| {
                (min_x..=max_x)
                    .filter_map(|x| {
                        if in_ellipse(x as f32, y as f32) {
                            let z = surface.height(x, y);
                            Some((x as f32, y as f32, z))
                        } else {
                            None
                        }
                    })
                    .fold(
                        (None::<(f32, f32, f32)>, None::<(f32, f32, f32)>),
                        |(trough, peak), point| {
                            let trough = match trough {
                                Some(t) if t.2 <= point.2 => Some(t),
                                _ => Some(point),
                            };
                            let peak = match peak {
                                Some(p) if p.2 >= point.2 => Some(p),
                                _ => Some(point),
                            };
                            (trough, peak)
                        },
                    )
            })
            .reduce(
                || (None, None),
                |a, b| {
                    let trough = match (a.0, b.0) {
                        (Some(t1), Some(t2)) => {
                            if t1.2 <= t2.2 {
                                Some(t1)
                            } else {
                                Some(t2)
                            }
                        }
                        (Some(t), None) | (None, Some(t)) => Some(t),
                        _ => None,
                    };
                    let peak = match (a.1, b.1) {
                        (Some(p1), Some(p2)) => {
                            if p1.2 >= p2.2 {
                                Some(p1)
                            } else {
                                Some(p2)
                            }
                        }
                        (Some(p), None) | (None, Some(p)) => Some(p),
                        _ => None,
                    };
                    (trough, peak)
                },
            );

        match (trough_opt, peak_opt) {
            (Some(trough_val), Some(peak_val)) => {
                self.center.z = trough_val.2 - peak_val.2;
                self.trough = Some(Vector3 {
                    x: trough_val.0,
                    y: trough_val.1,
                    z: trough_val.2,
                });
                self.peak = Some(Vector3 {
                    x: peak_val.0,
                    y: peak_val.1,
                    z: peak_val.2,
                });
            }
            _ => {
                self.center.z = 0.0;
                self.trough = Some(Vector3 {
                    x: self.center.x,
                    y: self.center.y,
                    z: 0.0,
                });
                self.peak = Some(Vector3 {
                    x: self.center.x,
                    y: self.center.y,
                    z: 0.0,
                });
            }
        }
    }
}
