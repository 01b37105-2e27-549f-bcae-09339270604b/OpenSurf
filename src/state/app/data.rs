use std::{fs::read_dir, path::PathBuf, thread::spawn};

use crate::{
    state::{HeightMap, sample::Sample},
    ui::status_bar::Message,
};

use colorgrad::{Color, Gradient, GradientColors, LinearGradient, preset};
use crossbeam_channel::{Receiver, unbounded};

#[derive(Clone)]
pub enum HeightMapGradient {
    Cividis(preset::CividisGradient),
    Cubehelix(preset::CubehelixGradient),
    Rainbow(preset::RainbowGradient),
    Sinebow(preset::SinebowGradient),
    Turbo(preset::TurboGradient),
    Custom(String, LinearGradient),
}

impl HeightMapGradient {
    pub fn name(&self) -> &str {
        match self {
            HeightMapGradient::Cividis(_) => "Cividis",
            HeightMapGradient::Cubehelix(_) => "Cubehelix",
            HeightMapGradient::Rainbow(_) => "Rainbow",
            HeightMapGradient::Sinebow(_) => "Sinebow",
            HeightMapGradient::Turbo(_) => "Turbo",
            HeightMapGradient::Custom(name, _) => name,
        }
    }

    pub fn at(&self, t: f32) -> Color {
        match self {
            HeightMapGradient::Cividis(grad) => grad.at(t),
            HeightMapGradient::Cubehelix(grad) => grad.at(t),
            HeightMapGradient::Rainbow(grad) => grad.at(t),
            HeightMapGradient::Sinebow(grad) => grad.at(t),
            HeightMapGradient::Turbo(grad) => grad.at(t),
            HeightMapGradient::Custom(_, grad) => grad.at(t),
        }
    }

    pub fn colors_iter(&self, n: usize) -> GradientColors<'_> {
        match self {
            HeightMapGradient::Cividis(grad) => grad.colors_iter(n),
            HeightMapGradient::Cubehelix(grad) => grad.colors_iter(n),
            HeightMapGradient::Rainbow(grad) => grad.colors_iter(n),
            HeightMapGradient::Sinebow(grad) => grad.colors_iter(n),
            HeightMapGradient::Turbo(grad) => grad.colors_iter(n),
            HeightMapGradient::Custom(_, grad) => grad.colors_iter(n),
        }
    }
}

pub struct AppData {
    samples: Vec<Sample>,
    selected_sample: usize,
    selected_impact: Option<usize>,
    loading_rx: Option<Receiver<Result<Sample, String>>>,

    gradients: Vec<HeightMapGradient>,
    selected_gradient: usize,

    global_min_max: (f64, f64),
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            samples: Vec::new(),
            selected_sample: 0,
            selected_impact: None,
            loading_rx: None,
            gradients: vec![
                HeightMapGradient::Cividis(preset::cividis()),
                HeightMapGradient::Cubehelix(preset::cubehelix_default()),
                HeightMapGradient::Rainbow(preset::rainbow()),
                HeightMapGradient::Sinebow(preset::sinebow()),
                HeightMapGradient::Turbo(preset::turbo()),
            ],
            selected_gradient: 0,
            global_min_max: (0.0, 0.0),
        }
    }
}

impl AppData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_samples(&mut self) -> Vec<Result<Sample, String>> {
        let mut results = Vec::new();

        if let Some(rx) = &self.loading_rx {
            for msg in rx.try_iter() {
                results.push(msg);
            }
        }

        results
    }

    pub fn load_samples(&mut self, path: PathBuf) -> Option<Message> {
        let (tx, rx) = unbounded();
        self.loading_rx = Some(rx);

        spawn(move || {
            let load_path = |path: PathBuf| match HeightMap::from_paths(&path, "./storage/maps") {
                Ok(height_map) => {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Unknown")
                        .to_string();

                    let _ = tx.send(Ok(Sample::new(
                        name,
                        Vec::new(),
                        "blue".to_owned(),
                        height_map,
                        None,
                    )));
                }
                Err(e) => {
                    let _ = tx.send(Err(e.to_string()));
                }
            };
            if path.is_file() {
                load_path(path);
            } else if let Ok(entries) = read_dir(&path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                        if ext == "txt" || ext == "bin" {
                            load_path(path);
                        }
                    }
                }
            }
        });

        Some(Message::info("Loading..."))
    }

    pub fn add_sample(&mut self, sample: Sample) {
        self.global_min_max = (
            self.global_min_max.0.min(sample.texture.local_min),
            self.global_min_max.1.max(sample.texture.local_max),
        );
        self.samples.push(sample);
        self.selected_sample = self.samples.len() - 1;
    }

    pub fn insert_sample(&mut self, index: usize, sample: Sample) {
        self.global_min_max = (
            self.global_min_max.0.min(sample.texture.local_min),
            self.global_min_max.1.max(sample.texture.local_max),
        );
        self.samples.insert(index, sample);
        self.selected_sample = index;
    }

    pub fn remove_sample(&mut self, index: usize) -> Sample {
        if index <= self.selected_sample && self.selected_sample != 0 {
            self.selected_sample -= 1;
        }
        let sample = self.samples.remove(index);
        self.global_min_max = (
            self.samples
                .iter()
                .map(|s| s.texture.local_min)
                .fold(f64::INFINITY, f64::min),
            self.samples
                .iter()
                .map(|s| s.texture.local_max)
                .fold(f64::NEG_INFINITY, f64::max),
        );
        sample
    }

    pub fn select_sample(&mut self, index: usize) {
        if index < self.samples.len() {
            self.selected_impact = None;
            self.selected_sample = index;
        }
    }

    pub fn global_min_max(&self) -> (f64, f64) {
        self.global_min_max
    }

    pub fn current_sample_id(&self) -> &usize {
        &self.selected_sample
    }

    pub fn samples(&self) -> &[Sample] {
        self.samples.as_slice()
    }

    pub fn current_sample_mut(&mut self) -> Option<&mut Sample> {
        self.samples.get_mut(self.selected_sample)
    }

    pub fn select_gradient(&mut self, index: usize) {
        if index < self.gradients.len() {
            self.selected_gradient = index;
        }
    }

    pub fn current_gradient(&self) -> &HeightMapGradient {
        self.gradients
            .get(self.selected_gradient)
            .expect("Gradient list cannot be empty")
    }

    pub fn current_gradient_id(&self) -> &usize {
        &self.selected_gradient
    }

    pub fn gradients(&self) -> &[HeightMapGradient] {
        &self.gradients.as_slice()
    }

    pub fn current_sample_dimentions(&self) -> Option<(usize, usize)> {
        self.samples
            .get(self.selected_sample)
            .and_then(|s| Some((s.height_map.width, s.height_map.height)))
    }
}
