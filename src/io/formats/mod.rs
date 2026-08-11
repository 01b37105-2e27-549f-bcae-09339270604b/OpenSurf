mod bin;
mod txt;

use std::path::Path;

use crate::project::Surface;

use crate::io::error::LoadError;

pub fn load_surface(path: &Path) -> Result<Surface, LoadError> {
    match path.extension().and_then(|e| e.to_str()) {
        Some("txt") => txt::load(path),
        Some("bin") => bin::load(path),
        _ => Err(LoadError::UnsupportedFormat),
    }
}
