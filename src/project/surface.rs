pub struct Surface {
    width: usize,
    height: usize,
    data: Box<[f32]>,
}

impl Surface {
    pub fn new(width: usize, height: usize, data: Box<[f32]>) -> Self {
        assert_eq!(width * height, data.len());

        Self {
            width,
            height,
            data,
        }
    }
}
