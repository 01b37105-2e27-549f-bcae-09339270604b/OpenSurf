use egui::emath::OrderedFloat;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

impl From<Rgba8> for [u8; 4] {
    fn from(color: Rgba8) -> Self {
        [color.r, color.g, color.b, color.a]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColorStop {
    pub t: OrderedFloat<f32>,
    pub color: Rgba8,
}

impl ColorStop {
    pub fn new(t: f32, color: Rgba8) -> Self {
        Self {
            t: OrderedFloat(t),
            color,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interpolation {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Step,
    Smoothstep,
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

pub fn apply_curve(mode: Interpolation, t: f32) -> f32 {
    match mode {
        Interpolation::Linear => t,
        Interpolation::EaseIn => t * t,
        Interpolation::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
        Interpolation::EaseInOut => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            }
        }
        Interpolation::Step => {
            if t < 1.0 {
                0.0
            } else {
                1.0
            }
        }
        Interpolation::Smoothstep => t * t * (3.0 - 2.0 * t),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Gradient {
    name: String,
    stops: Vec<ColorStop>,
    interpolation: Interpolation,
}

pub struct GradientLut<const N: usize> {
    pub data: [[u8; 4]; N],
}

impl Gradient {
    pub fn new(name: String, mut stops: Vec<ColorStop>, interpolation: Interpolation) -> Self {
        assert!(!stops.is_empty());

        stops.sort_by_key(|s| s.t);

        for pair in stops.windows(2) {
            assert!(pair[0].t < pair[1].t);
        }

        Self {
            name,
            stops,
            interpolation,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn stops(&self) -> &[ColorStop] {
        &self.stops
    }

    pub fn interpolation(&self) -> Interpolation {
        self.interpolation
    }

    pub fn lut<const N: usize>(&self) -> GradientLut<N> {
        GradientLut {
            data: std::array::from_fn(|i| {
                let t = if N <= 1 {
                    0.0
                } else {
                    i as f32 / (N - 1) as f32
                };

                self.rgba8_at(t)
            }),
        }
    }

    pub fn rgba8_at(&self, t: f32) -> [u8; 4] {
        let t = t.clamp(0.0, 1.0);

        let stops = &self.stops;

        if stops.len() == 1 {
            return stops[0].color.into();
        }

        if t <= stops[0].t.into_inner() {
            return stops[0].color.into();
        }

        if t >= stops[stops.len() - 1].t.into_inner() {
            return stops[stops.len() - 1].color.into();
        }

        let idx = stops.partition_point(|s| s.t.into_inner() < t);

        let a = &stops[idx - 1];
        let b = &stops[idx];

        let ta = a.t.into_inner();
        let tb = b.t.into_inner();

        let local_t = (t - ta) / (tb - ta);

        let local_t = apply_curve(self.interpolation, local_t);

        [
            lerp_u8(a.color.r, b.color.r, local_t),
            lerp_u8(a.color.g, b.color.g, local_t),
            lerp_u8(a.color.b, b.color.b, local_t),
            lerp_u8(a.color.a, b.color.a, local_t),
        ]
    }
}

pub mod preset {
    use crate::state::{ColorStop, Gradient, Interpolation, Rgba8};

    pub fn grayscale() -> Gradient {
        Gradient::new(
            "Grayscale".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 0, 0, 255)),
                ColorStop::new(1.0, Rgba8::new(255, 255, 255, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn viridis() -> Gradient {
        Gradient::new(
            "Viridis".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(68, 1, 84, 255)),
                ColorStop::new(0.25, Rgba8::new(59, 82, 139, 255)),
                ColorStop::new(0.5, Rgba8::new(33, 145, 140, 255)),
                ColorStop::new(0.75, Rgba8::new(94, 201, 98, 255)),
                ColorStop::new(1.0, Rgba8::new(253, 231, 37, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn inferno() -> Gradient {
        Gradient::new(
            "Inferno".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 0, 4, 255)),
                ColorStop::new(0.25, Rgba8::new(87, 15, 109, 255)),
                ColorStop::new(0.5, Rgba8::new(187, 55, 84, 255)),
                ColorStop::new(0.75, Rgba8::new(249, 142, 8, 255)),
                ColorStop::new(1.0, Rgba8::new(252, 255, 164, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn plasma() -> Gradient {
        Gradient::new(
            "Plasma".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(13, 8, 135, 255)),
                ColorStop::new(0.25, Rgba8::new(126, 3, 167, 255)),
                ColorStop::new(0.5, Rgba8::new(203, 71, 119, 255)),
                ColorStop::new(0.75, Rgba8::new(248, 149, 64, 255)),
                ColorStop::new(1.0, Rgba8::new(240, 249, 33, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn turbo() -> Gradient {
        Gradient::new(
            "Turbo".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(48, 18, 59, 255)),
                ColorStop::new(0.2, Rgba8::new(50, 103, 236, 255)),
                ColorStop::new(0.4, Rgba8::new(35, 171, 216, 255)),
                ColorStop::new(0.6, Rgba8::new(103, 220, 84, 255)),
                ColorStop::new(0.8, Rgba8::new(245, 209, 66, 255)),
                ColorStop::new(1.0, Rgba8::new(180, 4, 38, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn terrain() -> Gradient {
        Gradient::new(
            "Terrain".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 70, 140, 255)),
                ColorStop::new(0.2, Rgba8::new(70, 120, 200, 255)),
                ColorStop::new(0.25, Rgba8::new(240, 230, 140, 255)),
                ColorStop::new(0.4, Rgba8::new(50, 180, 75, 255)),
                ColorStop::new(0.7, Rgba8::new(100, 100, 100, 255)),
                ColorStop::new(1.0, Rgba8::new(255, 255, 255, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn heatmap() -> Gradient {
        Gradient::new(
            "Heatmap".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 0, 0, 255)),
                ColorStop::new(0.3, Rgba8::new(0, 0, 255, 255)),
                ColorStop::new(0.6, Rgba8::new(255, 0, 0, 255)),
                ColorStop::new(0.8, Rgba8::new(255, 255, 0, 255)),
                ColorStop::new(1.0, Rgba8::new(255, 255, 255, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn ice() -> Gradient {
        Gradient::new(
            "Ice".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 20, 40, 255)),
                ColorStop::new(0.4, Rgba8::new(0, 120, 180, 255)),
                ColorStop::new(0.7, Rgba8::new(180, 240, 255, 255)),
                ColorStop::new(1.0, Rgba8::new(255, 255, 255, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn jet() -> Gradient {
        Gradient::new(
            "Jet".to_owned(),
            vec![
                ColorStop::new(0.0, Rgba8::new(0, 0, 128, 255)),
                ColorStop::new(0.125, Rgba8::new(0, 0, 255, 255)),
                ColorStop::new(0.375, Rgba8::new(0, 255, 255, 255)),
                ColorStop::new(0.625, Rgba8::new(255, 255, 0, 255)),
                ColorStop::new(0.875, Rgba8::new(255, 0, 0, 255)),
                ColorStop::new(1.0, Rgba8::new(128, 0, 0, 255)),
            ],
            Interpolation::Linear,
        )
    }

    pub fn builtin_gradients() -> Vec<Gradient> {
        vec![
            grayscale(),
            viridis(),
            inferno(),
            plasma(),
            turbo(),
            terrain(),
            heatmap(),
            ice(),
            jet(),
        ]
    }
}
