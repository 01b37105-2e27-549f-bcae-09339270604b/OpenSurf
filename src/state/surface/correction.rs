use super::surface::Surface;

use std::{hash::Hasher, sync::OnceLock};

pub trait Correction: Send + Sync {
    fn apply(&self, s: &Surface, x: usize, y: usize, h: f32) -> f32;
    fn hash(&self, state: &mut dyn Hasher);
}

pub struct ClampCorrection {
    pub min: f32,
    pub max: f32,
}

impl Correction for ClampCorrection {
    fn apply(&self, _s: &Surface, _x: usize, _y: usize, h: f32) -> f32 {
        h.clamp(self.min, self.max)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        state.write_u32(self.min.to_bits());
        state.write_u32(self.max.to_bits());
        state.write_u8(1);
    }
}

pub struct PlaneCorrection {
    pub slope_x: Option<f32>,
    pub slope_y: Option<f32>,
    pub offset: Option<f32>,
    resolved: OnceLock<(f32, f32, f32)>,
}

impl PlaneCorrection {
    pub fn new(slope_x: Option<f32>, slope_y: Option<f32>, offset: Option<f32>) -> Self {
        Self {
            slope_x,
            slope_y,
            offset,
            resolved: OnceLock::new(),
        }
    }

    fn coefficients(&self, s: &Surface) -> (f32, f32, f32) {
        *self
            .resolved
            .get_or_init(|| match (self.slope_x, self.slope_y, self.offset) {
                (Some(mx), Some(my), Some(b)) => (mx, my, b),

                _ => {
                    let w = s.width - 1;
                    let h = s.height - 1;

                    let h00 = s.heightmap[0];
                    let h10 = s.heightmap[w];
                    let h01 = s.heightmap[h * s.width];
                    let h11 = s.heightmap[h * s.width + w];

                    let slope_x = ((h10 - h00) + (h11 - h01)) * 0.5 / w as f32;
                    let slope_y = ((h01 - h00) + (h11 - h10)) * 0.5 / h as f32;
                    let offset = h00;

                    (slope_x, slope_y, offset)
                }
            })
    }
}

impl Correction for PlaneCorrection {
    fn apply(&self, s: &Surface, x: usize, y: usize, h: f32) -> f32 {
        let (slope_x, slope_y, offset) = self.coefficients(s);

        h - (slope_x * x as f32 + slope_y * y as f32 + offset)
    }

    fn hash(&self, state: &mut dyn Hasher) {
        match self.slope_x {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        match self.slope_y {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        match self.offset {
            Some(v) => {
                state.write_u8(1);
                state.write_u32(v.to_bits());
            }
            None => state.write_u8(0),
        }

        state.write_u8(2);
    }
}
