use std::{fs::read_dir, path::PathBuf, thread};

use crossbeam_channel::{Receiver, Sender, unbounded};

use crate::{
    io::load_surface,
    project::{Document, DocumentId},
};

pub struct LoadingState {
    receiver: Receiver<Result<Document, String>>,
}

impl LoadingState {
    pub fn start(path: PathBuf) -> Self {
        let (tx, rx) = unbounded();

        thread::spawn(move || {
            load_path(path, tx);
        });

        Self { receiver: rx }
    }

    pub fn try_results(&self) -> impl Iterator<Item = Result<Document, String>> + '_ {
        self.receiver.try_iter()
    }
}

fn load_path(path: PathBuf, tx: Sender<Result<Document, String>>) {
    if path.is_file() {
        load_file(path, tx);
    } else if path.is_dir() {
        if let Ok(entries) = read_dir(path) {
            for entry in entries.flatten() {
                let path = entry.path();

                if is_supported(&path) {
                    load_file(path, tx.clone());
                }
            }
        }
    }
}

fn load_file(path: PathBuf, tx: Sender<Result<Document, String>>) {
    match load_surface(&path) {
        Ok(surface) => {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string();

            let document = Document::new(DocumentId::new(), name, surface);

            let _ = tx.send(Ok(document));
        }

        Err(e) => {
            let _ = tx.send(Err(e.to_string()));
        }
    }
}

fn is_supported(path: &PathBuf) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("txt") | Some("bin")
    )
}
