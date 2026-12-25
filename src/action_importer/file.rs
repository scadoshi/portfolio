//! What the import is told of a row that does not read as an action.

/// A data row that does not read as an action. The message names the file
/// and the row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RowError {
    /// The row's number as the file shows it.
    pub row: usize,
    /// What was wrong, naming the file and the row.
    pub message: String,
}

impl std::fmt::Display for RowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
