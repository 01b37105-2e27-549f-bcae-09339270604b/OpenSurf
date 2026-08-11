use std::hash::Hasher;

use crate::project::Correction;

pub struct PlaneCorrection {
    pub slope_x: f32,
    pub slope_y: f32,
    pub offset: f32,
}

impl Correction for PlaneCorrection {
    fn apply(&self, x: usize, y: usize, h: f32) -> f32 {
        h - (self.slope_x * x as f32 + self.slope_y * y as f32 + self.offset)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        state.write_u32(self.slope_x.to_bits());
        state.write_u32(self.slope_y.to_bits());
        state.write_u32(self.offset.to_bits());
        state.write_u8(2);
    }
}
