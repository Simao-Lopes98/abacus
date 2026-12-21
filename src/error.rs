use std::fmt;

/// An error with an optional position (in chars) inside the input line.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub msg: String,
    pub pos: Option<usize>,
}

impl Error {
    pub fn at(msg: impl Into<String>, pos: usize) -> Self {
        Error {
            msg: msg.into(),
            pos: Some(pos),
        }
    }

    pub fn new(msg: impl Into<String>) -> Self {
        Error {
            msg: msg.into(),
            pos: None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}
