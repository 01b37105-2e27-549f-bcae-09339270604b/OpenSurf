use std::hash::Hasher;

use crate::project::Correction;

pub struct ClampCorrection {
    pub min: f32,
    pub max: f32,
}

impl Correction for ClampCorrection {
    fn apply(&self, _x: usize, _y: usize, h: f32) -> f32 {
        h.clamp(self.min, self.max)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        state.write_u32(self.min.to_bits());
        state.write_u32(self.max.to_bits());
        state.write_u8(1);
    }
}
