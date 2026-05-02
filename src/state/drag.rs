use crate::state::vectors::Vector2;

use std::ops::BitOr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DragMode {
    None = 0,
    Move = 1,
    Left = 2,
    Right = 4,
    Top = 8,
    Bottom = 16,
    Rotate = 32,
}

impl BitOr for DragMode {
    type Output = DragMode;

    fn bitor(self, rhs: DragMode) -> DragMode {
        unsafe { std::mem::transmute(self as u8 | rhs as u8) }
    }
}

impl DragMode {
    pub fn contains(self, other: DragMode) -> bool {
        (self as u8 & other as u8) != 0
    }
}

#[derive(Clone, Copy)]
pub struct DragState {
    pub start_mouse: Vector2,
    pub initial_center: Vector2,
    pub initial_radii: Vector2,
    pub initial_rotation: f64,
}
