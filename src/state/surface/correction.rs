use std::hash::Hasher;

pub trait Correction: Send + Sync {
    fn apply(&self, x: usize, y: usize, h: f32) -> f32;
    fn hash(&self, state: &mut dyn Hasher);
}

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

pub struct PlaneCorrection {
    pub slope_x: f32,
    pub slope_y: f32,
    pub offset: f32,
}

impl PlaneCorrection {
    pub fn new(slope_x: f32, slope_y: f32, offset: f32) -> Self {
        Self {
            slope_x,
            slope_y,
            offset,
        }
    }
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
