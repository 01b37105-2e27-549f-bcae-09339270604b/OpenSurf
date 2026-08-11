use std::sync::Arc;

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
