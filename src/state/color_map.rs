use std::hash::Hash;

#[derive(Clone, Copy)]
pub struct ColorMap {
    offset: f32,                         // Neutral point
    scale: f32,                          // Strength of variation
    range_mode: RangeMode,               // How the input range is determined
    transfer_function: TransferFunction, // Shape of the mapping function
    symmetric: bool,                     // Mirror behavior around the neutral point
}

impl ColorMap {
    pub fn new(
        offset: f32,
        scale: f32,
        range_mode: RangeMode,
        transfer_function: TransferFunction,
        symmetric: bool,
    ) -> Self {
        Self {
            offset,
            scale,
            range_mode,
            transfer_function,
            symmetric,
        }
    }

    pub fn offset(&self) -> f32 {
        self.offset
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn range_mode(&self) -> RangeMode {
        self.range_mode
    }

    pub fn transfer_function(&self) -> TransferFunction {
        self.transfer_function
    }

    pub fn symmetric(&self) -> bool {
        self.symmetric
    }

    pub fn map(&self, value: f32, min_max: (f32, f32)) -> f32 {
        let (min, max) = min_max;

        if !value.is_finite() || !min.is_finite() || !max.is_finite() {
            return 0.5;
        }

        let range = max - min;
        if !range.is_finite() || range.abs() <= f32::EPSILON {
            return 0.5;
        }

        // Normalize the input to the gradient domain.
        let x = ((value - min) / range).clamp(0.0, 1.0);
        let offset = self.offset.clamp(0.0, 1.0);
        let distance = x - offset;

        if distance.abs() <= f32::EPSILON || self.scale == 0.0 {
            return x;
        }

        // Determine the distance scale on either side of the neutral point.
        let extent = if self.symmetric {
            offset.max(1.0 - offset)
        } else if distance < 0.0 {
            offset
        } else {
            1.0 - offset
        }
        .max(f32::EPSILON);

        let t = (distance.abs() / extent).clamp(0.0, 1.0);

        // Apply the selected redistribution curve.
        let curved = match self.transfer_function {
            TransferFunction::Linear => t,
            TransferFunction::Logarithmic => (1.0 + 9.0 * t).ln() / 10.0_f32.ln(),
            TransferFunction::Quadratic => t * t,
            TransferFunction::Power(power) => t.powf(power.max(0.01)),
            TransferFunction::Exponential => (t.exp() - 1.0) / (std::f32::consts::E - 1.0),
            TransferFunction::Sigmoid {
                steepness,
                midpoint,
            } => {
                let k = steepness.max(0.01);
                let midpoint = midpoint.clamp(0.0, 1.0);

                let sigmoid = |v: f32| 1.0 / (1.0 + (-k * (v - midpoint)).exp());

                let lo = sigmoid(0.0);
                let hi = sigmoid(1.0);

                ((sigmoid(t) - lo) / (hi - lo)).clamp(0.0, 1.0)
            }
        };

        let sign = if distance < 0.0 { -1.0 } else { 1.0 };

        let mapped = if self.scale > 0.0 {
            // Positive scale: expand colors away from the neutral point.
            x + sign * curved * extent * self.scale
        } else {
            // Negative scale: compress colors toward the neutral point.
            x + (offset - x) * curved * (-self.scale).min(1.0)
        };

        mapped.clamp(0.0, 1.0)
    }
}

impl Default for ColorMap {
    fn default() -> Self {
        Self {
            offset: 0.5,
            scale: 0.0,
            range_mode: RangeMode::Global,
            transfer_function: TransferFunction::Linear,
            symmetric: false,
        }
    }
}

impl Hash for ColorMap {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.offset.to_bits().hash(state);
        self.scale.to_bits().hash(state);
        self.range_mode.hash(state);
        self.transfer_function.hash(state);
        self.symmetric.hash(state);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum RangeMode {
    Global,                       // Range across all samples
    PerSample,                    // Range determined per sample
    Fixed { min: f32, max: f32 }, // Explicit minimum and maximum
}

impl Hash for RangeMode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);

        if let Self::Fixed { min, max } = self {
            min.to_bits().hash(state);
            max.to_bits().hash(state);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum TransferFunction {
    Logarithmic,
    Linear,
    Quadratic,
    Power(f32),
    Exponential,
    Sigmoid { steepness: f32, midpoint: f32 },
}

impl Hash for TransferFunction {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);

        match self {
            Self::Linear | Self::Logarithmic | Self::Quadratic | Self::Exponential => {}

            Self::Power(exponent) => {
                exponent.to_bits().hash(state);
            }

            Self::Sigmoid {
                steepness,
                midpoint,
            } => {
                steepness.to_bits().hash(state);
                midpoint.to_bits().hash(state);
            }
        }
    }
}
