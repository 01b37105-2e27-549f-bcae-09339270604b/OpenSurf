type Vector2 = (f32, f32);
type Vector3 = (f32, f32, f32);

pub struct Impact {
    pub center: Vector2,
    pub radii: Vector2,
    pub thickness: usize,
    pub rotation: f32,

    pub trough: Option<Vector3>,
    pub peak: Option<Vector3>,
    // drag_state: Option<DragState>,
    // drag_mode: DragMode,
}
