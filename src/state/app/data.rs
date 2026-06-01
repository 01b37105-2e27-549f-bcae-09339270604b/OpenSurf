use std::{fs::read_dir, path::PathBuf, thread::spawn};

use crate::{
    state::{
        Gradient,
        gradient::preset,
        sample::Sample,
        surface::{Correction, SurfaceLoader},
    },
    ui::status_bar::Message,
};

use crossbeam_channel::{Receiver, unbounded};

pub struct AppData {
    samples: Vec<Sample>,
    selected_sample: usize,
    selected_impact: Option<usize>,
    loading_rx: Option<Receiver<Result<Sample, String>>>,

    gradients: Vec<Gradient>,
    selected_gradient: usize,

    global_min_max: (f32, f32),
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            samples: Vec::new(),
            selected_sample: 0,
            selected_impact: None,
            loading_rx: None,
            gradients: preset::builtin_gradients(),
            selected_gradient: 0,
            global_min_max: (0.0, 0.0),
        }
    }
}

impl AppData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_loading(&self) -> bool {
        self.loading_rx.is_some()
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
            let load_path = |path: PathBuf| match SurfaceLoader::from_path(&path) {
                Ok(surface) => {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Unknown")
                        .to_string();

                    let _ = tx.send(Ok(Sample::new(
                        name,
                        Vec::new(),
                        "blue".to_owned(),
                        surface,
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
            self.global_min_max.0.min(sample.snapshot.min),
            self.global_min_max.1.max(sample.snapshot.max),
        );
        self.samples.push(sample);
        self.selected_sample = self.samples.len() - 1;
    }

    pub fn insert_sample(&mut self, index: usize, sample: Sample) {
        self.global_min_max = (
            self.global_min_max.0.min(sample.snapshot.min),
            self.global_min_max.1.max(sample.snapshot.max),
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
                .map(|s| s.snapshot.min)
                .fold(f32::INFINITY, f32::min),
            self.samples
                .iter()
                .map(|s| s.snapshot.max)
                .fold(f32::NEG_INFINITY, f32::max),
        );
        sample
    }

    pub fn select_sample(&mut self, index: usize) {
        if index < self.samples.len() {
            self.selected_impact = None;
            self.selected_sample = index;
        }
    }

    pub fn global_min_max(&self) -> (f32, f32) {
        self.global_min_max
    }

    pub fn current_sample_id(&self) -> &usize {
        &self.selected_sample
    }

    pub fn samples(&self) -> &[Sample] {
        self.samples.as_slice()
    }

    pub fn current_sample(&self) -> Option<&Sample> {
        self.samples.get(self.selected_sample)
    }

    pub fn current_sample_mut(&mut self) -> Option<&mut Sample> {
        self.samples.get_mut(self.selected_sample)
    }

    pub fn select_gradient(&mut self, index: usize) {
        if index < self.gradients.len() {
            self.selected_gradient = index;
        }
    }

    pub fn current_gradient(&self) -> &Gradient {
        self.gradients
            .get(self.selected_gradient)
            .expect("Expect gradient list not to be empty")
    }

    pub fn current_gradient_id(&self) -> &usize {
        &self.selected_gradient
    }

    pub fn gradients(&self) -> &[Gradient] {
        &self.gradients.as_slice()
    }

    pub fn current_sample_dimensions(&self) -> Option<(usize, usize, f32, f32)> {
        self.samples.get(self.selected_sample).and_then(|s| {
            Some((
                s.snapshot.width,
                s.snapshot.height,
                s.snapshot.min,
                s.snapshot.max,
            ))
        })
    }

    pub fn add_correction(
        &mut self,
        sample_index: usize,
        correction: Box<dyn Correction>,
    ) -> Result<usize, String> {
        if let Some(sample) = self.samples.get_mut(sample_index) {
            let index = sample.add_correction(correction);
            self.global_min_max = (
                self.samples
                    .iter()
                    .map(|s| s.snapshot.min)
                    .fold(f32::INFINITY, f32::min),
                self.samples
                    .iter()
                    .map(|s| s.snapshot.max)
                    .fold(f32::NEG_INFINITY, f32::max),
            );
            Ok(index)
        } else {
            Err("No such Sample".to_owned())
        }
    }

    pub fn remove_correction(
        &mut self,
        sample_index: usize,
        inserted_at: usize,
    ) -> Result<Box<dyn Correction>, String> {
        if let Some(sample) = self.samples.get_mut(sample_index) {
            let correction = sample.remove_correction(inserted_at);
            self.global_min_max = (
                self.samples
                    .iter()
                    .map(|s| s.snapshot.min)
                    .fold(f32::INFINITY, f32::min),
                self.samples
                    .iter()
                    .map(|s| s.snapshot.max)
                    .fold(f32::NEG_INFINITY, f32::max),
            );
            correction
        } else {
            Err("No such Sample".to_owned())
        }
    }
}
