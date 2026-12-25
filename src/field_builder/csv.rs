//! The records of a simple CSV: one to a line, a cell in quotes keeping its commas. A quote or a
//! line break inside a cell isn't read, and the demo's file has neither.

/// One record, with the line it is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StringRecord {
    cells: Vec<String>,
    line: usize,
}

impl StringRecord {
    /// The cells in order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &str> {
        self.cells.iter().map(String::as_str)
    }

    /// The cell at `index`, if the record is that long.
    pub(crate) fn get(&self, index: usize) -> Option<&str> {
        self.cells.get(index).map(String::as_str)
    }

    /// How many cells there are.
    pub(crate) fn len(&self) -> usize {
        self.cells.len()
    }

    /// The line in the file, counted from 1.
    pub(crate) fn line(&self) -> usize {
        self.line
    }
}

/// The records of `source`, the header first. Empty lines are passed over.
pub(crate) fn records(source: &str) -> impl Iterator<Item = StringRecord> {
    let lines = source.lines().zip(1..);
    lines
        .filter(|(text, _)| !text.is_empty())
        .map(|(text, line)| {
            let mut is_quoted = false;
            let cells = text.split(|c| {
                is_quoted ^= c == '"';
                c == ',' && !is_quoted
            });
            StringRecord {
                cells: cells
                    .map(|cell| cell.trim_matches('"').to_string())
                    .collect(),
                line,
            }
        })
}
