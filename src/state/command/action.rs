use std::path::PathBuf;

use crate::{
    state::{
        ColorMap, Gradient,
        app::{AppData, data::CorrectionError},
        sample::Sample,
        surface::Correction,
    },
    ui::status_bar::Message,
};

pub trait Command {
    fn apply(&mut self, data: &mut AppData) -> Option<Message>;
    fn undo(&mut self, data: &mut AppData) -> Option<Message>;
}

pub enum Action {
    Quit,
    Undo,
    Redo,
    Command(Box<dyn Command>),
}

pub struct SelectSample {
    old: Option<usize>,
    new: usize,
}

impl SelectSample {
    pub fn new(index: usize) -> Self {
        Self {
            old: None,
            new: index,
        }
    }
}

impl Command for SelectSample {
    fn apply(&mut self, data: &mut AppData) -> Option<Message> {
        if self.old.is_none() {
            self.old = Some(*data.current_sample_id());
        }
        data.select_sample(self.new);
        None
    }

    fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        let old = self.old.expect("undo called before apply");
        data.select_sample(old);
        None
    }
}

pub struct DeleteSample {
    sample: Option<Sample>,
    index: usize,
}

impl DeleteSample {
    pub fn new(index: usize) -> Self {
        Self {
            sample: None,
            index,
        }
    }
}

impl Command for DeleteSample {
    fn apply(&mut self, data: &mut AppData) -> Option<Message> {
        if self.sample.is_none() {
            self.sample = Some(data.remove_sample(self.index));
        }
        None
    }

    fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        data.insert_sample(
            self.index,
            self.sample.take().expect("undo called before apply"),
        );
        Some(Message::info("Restored sample"))
    }
}

pub struct LoadSamples {
    path: PathBuf,
    index: Vec<usize>,
}

impl LoadSamples {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            index: Vec::new(),
        }
    }
}

impl Command for LoadSamples {
    fn apply(&mut self, data: &mut AppData) -> Option<Message> {
        let start = data.samples().len();
        data.load_samples(self.path.clone());
        self.index = (start..data.samples().len()).collect();
        Some(Message::success("sample(s) loaded"))
    }

    fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        for &index in self.index.iter().rev() {
            data.remove_sample(index);
        }
        None
    }
}

pub struct AddCorrection {
    sample_idx: usize,
    correction: Option<Correction>,
    inserted_at: Option<usize>,
}

impl AddCorrection {
    pub fn new(sample_idx: usize, correction: Correction) -> Self {
        Self {
            sample_idx,
            correction: Some(correction),
            inserted_at: None,
        }
    }
}

impl Command for AddCorrection {
    fn apply(&mut self, data: &mut AppData) -> Option<Message> {
        if let Some(idx) = data.add_correction(self.sample_idx, self.correction.take().unwrap()) {
            self.inserted_at = Some(idx);
            None
        } else {
            Some(Message::error("Cannot correct nonexistent sample"))
        }
    }

    fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        match data.remove_correction(self.sample_idx, self.inserted_at.take().unwrap()) {
            Ok(correction) => {
                self.correction = Some(correction);
                None
            }
            Err(e) => Some(Message::error(match e {
                CorrectionError::NoSuchSample => "Cannot remove correction from nonexistent sample",
                CorrectionError::NoSuchCorrection => "Cannot undo nonexistent correction",
            })),
        }
    }
}

pub struct SetColorMap {
    gradient: Gradient,
    color_map: ColorMap,
    previous: Option<(Gradient, ColorMap)>,
}

impl SetColorMap {
    pub fn new(gradient: Gradient, color_map: ColorMap) -> Self {
        Self {
            gradient,
            color_map,
            previous: None,
        }
    }
}

impl Command for SetColorMap {
    fn apply(&mut self, data: &mut AppData) -> Option<Message> {
        self.previous = Some((data.gradient().clone(), data.color_map().clone()));
        data.set_gradient(&self.gradient);
        data.set_color_map(self.color_map);
        None
    }

    fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        if let Some((gradient, color_map)) = self.previous.take() {
            self.previous = Some((self.gradient.clone(), self.color_map));
            data.set_gradient(&gradient);
            data.set_color_map(color_map);
            self.gradient = gradient;
            self.color_map = color_map;
            None
        } else {
            Some(Message::error("Cannot undo never applied change"))
        }
    }
}
