use std::hash::Hash;
use std::hash::Hasher;

pub enum Correction {
    Plane {
        slope_x: f32,
        slope_y: f32,
        offset: f32,
    },
    Filter {
        filter_type: FilterType,
        filter_function: FilterFunction,
    },
}

impl Correction {
    pub fn plane_correction(slope_x: f32, slope_y: f32, offset: f32) -> Self {
        Self::Plane {
            slope_x,
            slope_y,
            offset,
        }
    }
    pub fn filter_correction(filter_type: FilterType, filter_function: FilterFunction) -> Self {
        Self::Filter {
            filter_type,
            filter_function,
        }
    }
    pub fn apply(&self, x: usize, y: usize, h: f32) -> f32 {
        match self {
            Correction::Plane {
                slope_x,
                slope_y,
                offset,
            } => h - (slope_x * x as f32 + slope_y * y as f32 + offset),
            Correction::Filter {
                filter_type,
                filter_function,
            } => match filter_type {
                FilterType::LowPass { max: min } => {
                    if h <= *min {
                        h
                    } else {
                        filter_function.blend(h, *min)
                    }
                }
                FilterType::HighPass { min: max } => {
                    if h >= *max {
                        h
                    } else {
                        filter_function.blend(h, *max)
                    }
                }
                FilterType::BandPass { min, max } => {
                    let target = h.clamp(*min, *max);
                    if target == h {
                        h
                    } else {
                        filter_function.blend(h, target)
                    }
                }
            },
        }
    }
}

impl Hash for Correction {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Plane {
                slope_x,
                slope_y,
                offset,
            } => {
                slope_x.to_bits().hash(state);
                slope_y.to_bits().hash(state);
                offset.to_bits().hash(state);
            }
            Self::Filter {
                filter_type,
                filter_function,
            } => {
                filter_type.hash(state);
                filter_function.hash(state);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum FilterFunction {
    Hard,
    Linear { steepness: u32 },
    Sigmoid { steepness: u32, midpoint: f32 },
}

impl FilterFunction {
    fn weight(&self, distance: f32) -> f32 {
        match self {
            Self::Hard => 1.0,
            Self::Linear { steepness: 0 } => 1.0,
            Self::Sigmoid { steepness: 0, .. } => 1.0,
            Self::Linear { steepness } => (distance / *steepness as f32 / 100.0).clamp(0.0, 1.0),
            Self::Sigmoid {
                steepness,
                midpoint,
            } => 1.0 / (1.0 + (-(distance - midpoint) * (*steepness as f32 / 100.0)).exp()),
        }
    }
    pub fn blend(&self, value: f32, target: f32) -> f32 {
        value + self.weight((value - target).abs()) * (target - value)
    }
}

impl Hash for FilterFunction {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Hard => {}
            Self::Linear { steepness } => {
                steepness.hash(state);
            }
            Self::Sigmoid {
                steepness,
                midpoint,
            } => {
                steepness.hash(state);
                midpoint.to_bits().hash(state);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum FilterType {
    LowPass { max: f32 },
    HighPass { min: f32 },
    BandPass { min: f32, max: f32 },
}

impl Hash for FilterType {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::LowPass { max: min } => {
                min.to_bits().hash(state);
            }
            Self::HighPass { min: max } => {
                max.to_bits().hash(state);
            }
            Self::BandPass { min, max } => {
                min.to_bits().hash(state);
                max.to_bits().hash(state);
            }
        }
    }
}
