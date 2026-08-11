use std::{fmt, io};

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    UnsupportedFormat,
    InvalidFormat(String),
}

impl From<io::Error> for LoadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),

            Self::UnsupportedFormat => {
                write!(f, "Unsupported file format")
            }

            Self::InvalidFormat(message) => {
                write!(f, "{message}")
            }
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
