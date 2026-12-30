//! What the Home page is made of: the intro paragraph and the three project
//! rows, each with the one thing that proves its project. The page renders
//! from these, so the order and the words are checked here, not in markup.

use crate::data::Link;

/// The widest a row's text runs, in characters. The text column is 34rem at
/// the site's body size, which holds about sixty characters a line, so this
/// keeps every summary to three lines.
#[cfg(test)]
const TEXT_BUDGET: usize = 180;

/// The role, which reads on from the name before it in the intro.
pub(crate) const ROLE: &str = "software engineer at Halo Software.";

/// The about text, which follows the role in the same paragraph.
pub(crate) const ABOUT: &str = "I spent four years building request-management systems for cities, universities and big tech, and wrote the CLI tools that turned multi-week data migrations into one command.";

/// The languages, which end the same paragraph.
pub(crate) const LANGUAGES: &str = "C# at work, Rust on my own time.";

/// What a line of an excerpt did to the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// The line was already there and stays.
    Context,
    /// The fix took the line out.
    Removed,
    /// The fix put the line in.
    Added,
}

impl Mark {
    /// The sign that leads the line; context lines lead with nothing.
    pub(crate) const fn sign(self) -> &'static str {
        match self {
            Self::Context => "",
            Self::Removed => "-",
            Self::Added => "+",
        }
    }

    /// The class that colors the sign.
    pub(crate) const fn class(self) -> &'static str {
        match self {
            Self::Context => "mark",
            Self::Removed => "mark mark-removed",
            Self::Added => "mark mark-added",
        }
    }
}

/// A few lines of real code with the commit they come from. `build.rs`
/// highlights `code` the way it does a project page's snippets, so `lang` and
/// `code` stay string literals.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Excerpt {
    /// The tree-sitter grammar, "rust" or "csharp".
    pub lang: &'static str,
    /// The lines without their signs, one per entry in `marks`.
    pub code: &'static str,
    /// What the fix did to each line of `code`, in order.
    pub marks: &'static [Mark],
    /// The commit the lines are from.
    pub source: Link,
}

/// The proof a row puts beside its project.
#[derive(Debug)]
pub(crate) enum Proof {
    /// The live hand of cards from the project page.
    Hand,
    /// The benchmark chart from the project page.
    Benchmark,
    /// The fix to a bug, as a caption, the function it is in and the lines.
    Fix {
        /// The sentence that sets the fix up, ending where the function's
        /// name goes.
        caption: &'static str,
        /// The function the fix is in, set as code at the caption's end.
        function: &'static str,
        /// The lines of the fix.
        excerpt: Excerpt,
    },
}

/// One project on Home: which project and what proves it.
#[derive(Debug)]
pub(crate) struct HomeRow {
    /// The project's slug in the data file.
    pub slug: &'static str,
    /// The proof beside the project's name and line.
    pub proof: Proof,
}

/// The rows in the order they read.
pub(crate) static ROWS: [HomeRow; 3] = [
    HomeRow {
        slug: "zwipe",
        proof: Proof::Hand,
    },
    HomeRow {
        slug: "steller",
        proof: Proof::Benchmark,
    },
    HomeRow {
        slug: "heron",
        proof: Proof::Fix {
            caption: "Steller answered ERR missing crlf terminator to any command that arrived in two reads. The fix, in",
            function: "Frame::parse_bulk_string",
            excerpt: Excerpt {
                lang: "rust",
                code: "let Some((payload, rest)) = bytes.split_at_checked(len) else {
return Err(FrameError::MissingTerminator);
return Err(FrameError::Incomplete);
};
if rest.len() < 2 {
    return Err(FrameError::Incomplete);
}",
                marks: &[
                    Mark::Context,
                    Mark::Removed,
                    Mark::Added,
                    Mark::Context,
                    Mark::Added,
                    Mark::Added,
                    Mark::Added,
                ],
                source: Link {
                    label: "steller 8dfbcf1, Sep 30, 2026",
                    url: "https://github.com/scadoshi/steller/commit/8dfbcf1",
                },
            },
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::code_block;
    use crate::data;

    #[test]
    fn three_rows_in_the_order_they_read() {
        let slugs: Vec<&str> = ROWS.iter().map(|row| row.slug).collect();
        assert_eq!(slugs, ["zwipe", "steller", "heron"]);
    }

    #[test]
    fn every_row_is_a_project_with_a_name_and_a_line() {
        for row in &ROWS {
            let project = data::find_project(row.slug);
            assert!(project.is_some(), "no project {}", row.slug);
            if let Some(project) = project {
                assert!(!project.name.is_empty() && !project.summary.is_empty());
            }
        }
    }

    #[test]
    fn each_proof_is_the_one_its_project_page_shows() {
        assert!(matches!(ROWS[0].proof, Proof::Hand));
        assert!(matches!(ROWS[1].proof, Proof::Benchmark));
        assert!(matches!(ROWS[2].proof, Proof::Fix { .. }));
    }

    #[test]
    fn no_row_runs_past_the_text_budget() {
        for row in &ROWS {
            let summary = data::find_project(row.slug).map_or("", |p| p.summary);
            assert!(summary.len() <= TEXT_BUDGET, "{} summary", row.slug);
            if let Proof::Fix {
                caption, function, ..
            } = &row.proof
            {
                // The caption sits in the media column, wider than the text
                // column, so it takes twice the budget.
                assert!(
                    caption.len() + function.len() <= 2 * TEXT_BUDGET,
                    "{} caption",
                    row.slug
                );
            }
        }
    }

    #[test]
    fn the_intro_is_the_role_then_the_about_text() {
        assert!(ROLE.starts_with("software engineer at Halo Software."));
        assert!(ABOUT.starts_with("I spent four years"));
        assert!(!ROLE.contains('\n') && !ABOUT.contains('\n'));
    }

    #[test]
    fn the_heron_fix_shows_the_lines_the_mock_does() {
        let Proof::Fix { excerpt, .. } = &ROWS[2].proof else {
            panic!("heron's proof is the fix");
        };
        let lines: Vec<&str> = excerpt.code.lines().collect();
        assert_eq!(lines.len(), excerpt.marks.len());
        assert_eq!(
            lines.first().copied(),
            Some("let Some((payload, rest)) = bytes.split_at_checked(len) else {")
        );
        assert!(lines.contains(&"return Err(FrameError::MissingTerminator);"));
        assert_eq!(lines.last().copied(), Some("}"));
        let removed = excerpt
            .marks
            .iter()
            .filter(|m| **m == Mark::Removed)
            .count();
        assert_eq!(removed, 1, "the fix takes one line out");
        assert_eq!(excerpt.marks.first(), Some(&Mark::Context));
    }

    #[test]
    fn the_commit_link_is_https_and_in_the_steller_repo() {
        let Proof::Fix { excerpt, .. } = &ROWS[2].proof else {
            panic!("heron's proof is the fix");
        };
        let steller = data::find_project("steller").map(|p| p.repo_url);
        assert!(excerpt.source.url.starts_with("https://"));
        assert!(
            steller.is_some_and(|repo| excerpt.source.url.starts_with(&format!("{repo}/commit/")))
        );
        assert!(excerpt.source.label.contains("8dfbcf1"));
    }

    #[test]
    fn the_excerpt_is_highlighted_line_for_line() {
        let Proof::Fix { excerpt, .. } = &ROWS[2].proof else {
            panic!("heron's proof is the fix");
        };
        let html = code_block::highlighted(excerpt.code.trim());
        assert!(html.is_some(), "build.rs did not highlight the excerpt");
        assert_eq!(
            html.map_or(0, |html| html.split('\n').count()),
            excerpt.marks.len()
        );
    }

    #[test]
    fn signs_are_plain_hyphens_and_pluses() {
        assert_eq!(Mark::Context.sign(), "");
        assert_eq!(Mark::Removed.sign(), "-");
        assert_eq!(Mark::Added.sign(), "+");
    }
}
