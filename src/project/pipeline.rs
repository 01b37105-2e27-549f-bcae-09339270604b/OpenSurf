use std::{collections::HashMap, sync::Arc};

use crate::project::{Correction, SnapshotId, Surface, SurfaceSnapshot};

pub struct ProcessingPipeline {
    corrections: Vec<Box<dyn Correction>>,
    cache: HashMap<SnapshotId, Arc<SurfaceSnapshot>>,
}

impl ProcessingPipeline {
    pub fn new() -> Self {
        Self {
            corrections: Vec::new(),
            cache: HashMap::new(),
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

    pub fn execute(&self, surface: &Surface) -> Arc<SurfaceSnapshot> {
        todo!();
    }
}
