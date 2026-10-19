use std::path::PathBuf;

use crate::{
    state::{
        app::{AppData, AppView, data::CorrectionError},
        sample::Sample,
        surface::Correction,
    },
    ui::status_bar::Message,
};

pub trait Command {
    fn apply(&mut self, data: &mut AppData, view: &mut AppView) -> Option<Message>;
    fn undo(&mut self, data: &mut AppData, view: &mut AppView) -> Option<Message>;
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
    fn apply(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        if self.old.is_none() {
            self.old = Some(*data.current_sample_id());
        }
        data.select_sample(self.new);
        None
    }

    fn undo(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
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
    fn apply(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        if self.sample.is_none() {
            self.sample = Some(data.remove_sample(self.index));
        }
        None
    }

    fn undo(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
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
    fn apply(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        let start = data.samples().len();
        data.load_samples(self.path.clone());
        self.index = (start..data.samples().len()).collect();
        Some(Message::success("sample(s) loaded"))
    }

    fn undo(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        for &index in self.index.iter().rev() {
            data.remove_sample(index);
        }
        None
    }
}

pub struct ToggleGlobalMinMax;

impl ToggleGlobalMinMax {
    pub fn new() -> Self {
        Self
    }
}

impl Command for ToggleGlobalMinMax {
    fn apply(&mut self, _data: &mut AppData, view: &mut AppView) -> Option<Message> {
        view.global_min_max.toggle();
        None
    }
    fn undo(&mut self, _data: &mut AppData, view: &mut AppView) -> Option<Message> {
        view.global_min_max.toggle();
        None
    }
}

pub struct SelectGradient {
    old_index: Option<usize>,
    new_index: usize,
}

impl SelectGradient {
    pub fn new(index: usize) -> Self {
        Self {
            old_index: None,
            new_index: index,
        }
    }
}

impl Command for SelectGradient {
    fn apply(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        if self.old_index.is_none() {
            self.old_index = Some(*data.current_gradient_id());
        }
        data.select_gradient(self.new_index);
        None
    }
    fn undo(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        let old_index = self.old_index.expect("undo called before apply");
        data.select_gradient(old_index);
        None
    }
}

pub struct AddCorrection {
    sample_idx: usize,
    correction: Option<Box<dyn Correction>>,
    inserted_at: Option<usize>,
}

impl AddCorrection {
    pub fn new(sample_idx: usize, correction: Box<dyn Correction>) -> Self {
        Self {
            sample_idx,
            correction: Some(correction),
            inserted_at: None,
        }
    }
}

impl Command for AddCorrection {
    fn apply(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
        if let Some(idx) = data.add_correction(self.sample_idx, self.correction.take().unwrap()) {
            self.inserted_at = Some(idx);
            None
        } else {
            Some(Message::error("Cannot correct nonexistent sample"))
        }
    }

    fn undo(&mut self, data: &mut AppData, _view: &mut AppView) -> Option<Message> {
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
