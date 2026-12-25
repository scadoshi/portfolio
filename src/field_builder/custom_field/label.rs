//! The label users see on a field.

use std::fmt::Display;

use thiserror::Error;

/// The most characters Halo takes in a label.
const MAX_LEN: usize = 256;

/// Why a label is invalid.
#[derive(Debug, Error)]
pub(crate) enum ParseLabelError {
    /// Nothing is left once trimmed.
    #[error("cannot be empty")]
    Empty,
    /// Too many characters once trimmed.
    #[error("cannot be longer than {} characters", MAX_LEN)]
    TooLong,
}

/// A trimmed label of 1 to 256 characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Label(String);

impl Label {
    /// The label, trimmed.
    ///
    /// # Errors
    ///
    /// Fails when the trimmed label is empty or longer than 256 characters.
    pub(crate) fn new(label: &str) -> Result<Self, ParseLabelError> {
        let trimmed = label.trim();
        if trimmed.is_empty() {
            Err(ParseLabelError::Empty)
        } else if trimmed.chars().count() > MAX_LEN {
            Err(ParseLabelError::TooLong)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
