use std::sync::Arc;

use crate::project::{Correction, Impact, ProcessingPipeline, Surface, SurfaceSnapshot};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(pub u64);

pub struct Document {
    id: DocumentId,
    name: String,
    surface: Surface,
    pipeline: ProcessingPipeline,
    impacts: Vec<Impact>,
    snapshot_cache: Option<Arc<SurfaceSnapshot>>,
}

impl Document {
    pub fn new(id: DocumentId, name: String, surface: Surface) -> Self {
        Self {
            id,
            name,
            surface,
            pipeline: ProcessingPipeline::new(),
            impacts: Vec::new(),
            snapshot_cache: None,
        }
    }

    fn invalidate(&mut self) {
        self.snapshot_cache = None;
    }

    pub fn add_correction(&mut self, correction: Box<dyn Correction>) -> usize {
        self.invalidate();
        self.pipeline.add_correction(correction)
    }

    pub fn remove_correction(&mut self, index: usize) -> Option<Box<dyn Correction>> {
        self.invalidate();
        self.pipeline.remove_correction(index)
    }

    pub fn snapshot(&mut self) -> Arc<SurfaceSnapshot> {
        if self.snapshot_cache.is_none() {
            self.snapshot_cache = Some(self.pipeline.execute(&self.surface));
        }

        self.snapshot_cache.as_ref().unwrap().clone()
    }
}
