use std::hash::Hasher;

pub trait Correction: Send + Sync {
    fn apply(&self, x: usize, y: usize, h: f32) -> f32;
    fn hash(&self, state: &mut dyn Hasher);
}
