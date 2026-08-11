use std::path::PathBuf;

use crate::{app::LoadingState, project::DocumentId, render::Gradient};

pub struct AppState {
    selected_document: Option<DocumentId>,
    selected_gradient: usize,
    gradients: Vec<Gradient>,
    loading: Option<LoadingState>,
}

impl AppState {
    pub fn start_loading(&mut self, path: PathBuf) {
        self.loading = Some(LoadingState::start(path));
    }
}
