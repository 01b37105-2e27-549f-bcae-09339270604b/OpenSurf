pub struct Toggle {
    enabled: bool,
}

impl Toggle {
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

pub struct AppView {
    pub global_min_max: Toggle,
    // pub color_scale: Toggle,
    // pub distance_scale: Toggle,
    // pub depth_values: Toggle,
}

impl Default for AppView {
    fn default() -> Self {
        Self {
            global_min_max: Toggle { enabled: false },
            // color_scale: Toggle { enabled: false },
            // distance_scale: Toggle { enabled: false },
            // depth_values: Toggle { enabled: false },
        }
    }
}

impl AppView {
    pub fn new() -> Self {
        Self::default()
    }
}
