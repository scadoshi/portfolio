//! What the project pages' demos share: the lines of source they put on show.

/// A few lines of a project's source. `build.rs` highlights `code` as it does the page snippets,
/// so `lang` and `code` stay string literals. A `// ...` line stands for lines left out.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Excerpt {
    /// The file the lines are from, under `src/lib`.
    pub file: &'static str,
    /// The tree-sitter grammar.
    pub lang: &'static str,
    /// The lines, without the indent of the `impl` they sit in.
    pub code: &'static str,
}

impl Excerpt {
    /// The index of the `nth` line that starts with `text`, indent aside.
    pub(crate) fn line(&self, text: &str, nth: usize) -> Option<usize> {
        self.code
            .lines()
            .enumerate()
            .filter(|(_, line)| line.trim_start().starts_with(text))
            .map(|(i, _)| i)
            .nth(nth)
    }
}
