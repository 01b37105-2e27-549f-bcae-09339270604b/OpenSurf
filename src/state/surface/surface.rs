use super::correction::Correction;

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SnapshotId(u64);

pub struct SurfaceSnapshot {
    pub width: usize,
    pub height: usize,
    pub length: usize,
    pub min: f32,
    pub max: f32,
    pub key: SnapshotId,
    data: Arc<[f32]>,
}

pub struct Surface {
    width: usize,
    height: usize,
    heightmap: Box<[f32]>,
    corrections: Vec<Box<dyn Correction>>,
    snapshot_cache: HashMap<SnapshotId, Arc<SurfaceSnapshot>>,
}

impl SurfaceSnapshot {
    #[inline(always)]
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn value(&self, x: usize, y: usize) -> f32 {
        self.data[self.idx(x, y)]
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }
}

impl Surface {
    pub fn new(width: usize, height: usize, heightmap: Box<[f32]>) -> Self {
        assert_eq!(heightmap.len(), width * height);

        Self {
            width,
            height,
            heightmap,
            corrections: Vec::new(),
            snapshot_cache: HashMap::new(),
        }
    }

    pub fn add_correction(&mut self, correction: Box<dyn Correction>) -> usize {
        self.corrections.push(correction);
        self.corrections.len() - 1
    }

    pub fn remove_correction(&mut self, index: usize) -> Option<Box<dyn Correction>> {
        if self.corrections.len() > index {
            Some(self.corrections.remove(index))
        } else {
            None
        }
    }

    pub fn get_cache_key(&self) -> SnapshotId {
        let mut hasher = DefaultHasher::new();
        self.width.hash(&mut hasher);
        self.height.hash(&mut hasher);
        for correction in &self.corrections {
            correction.hash(&mut hasher);
        }
        SnapshotId(hasher.finish())
    }

    pub fn bake(&mut self) -> Arc<SurfaceSnapshot> {
        let cache_key = self.get_cache_key();

        if !self.snapshot_cache.contains_key(&cache_key) {
            let width = self.width;
            let height = self.height;

            let mut out = vec![0.0f32; self.heightmap.len()];

            let mut min = f32::INFINITY;
            let mut max = f32::NEG_INFINITY;

            for y in 0..height {
                for x in 0..width {
                    let idx = y * width + x;

                    let mut h = self.heightmap[idx];

                    for c in &self.corrections {
                        h = c.apply(x, y, h);
                    }

                    out[idx] = h;

                    if h < min {
                        min = h;
                    }
                    if h > max {
                        max = h;
                    }
                }
            }

            self.snapshot_cache.insert(
                cache_key,
                Arc::new(SurfaceSnapshot {
                    width,
                    height,
                    length: width * height,
                    data: out.into(),
                    min,
                    max,
                    key: cache_key,
                }),
            );
        }

        self.snapshot_cache
            .get(&cache_key)
            .expect("Expect cache key to exist after insert")
            .clone()
    }
}
