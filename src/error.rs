use std::fmt;
use std::io;

#[derive(Debug)]
pub enum ProbeError {
    InvalidNumber { flag: &'static str, value: String },
    UnknownArgument(String),
    MissingValue(&'static str),
    WidthUnavailable,
    Io(io::Error),
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNumber { flag, value } => write!(f, "{flag} expects a positive integer, got {value:?}"),
            Self::UnknownArgument(arg) => write!(f, "unknown argument: {arg}"),
            Self::MissingValue(flag) => write!(f, "{flag} requires a value"),
            Self::WidthUnavailable => write!(f, "could not resolve a positive terminal width"),
            Self::Io(err) => write!(f, "i/o error: {err}"),
        }
    }
}

impl std::error::Error for ProbeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for ProbeError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub type ProbeResult<T> = Result<T, ProbeError>;
