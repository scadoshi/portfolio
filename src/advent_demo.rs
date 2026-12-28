//! The scenes of the demo the Rustmas and Sharpmas pages share: one made-up day solved in both
//! languages, checked by the independent solver, and the contract both write it to.

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// The same part of the job in both languages. What does the same thing is on the same line of
/// each, so one band runs across the two.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pair {
    pub rust: Excerpt,
    pub csharp: Excerpt,
}

/// The language whose panel and lane come first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lead {
    Rust,
    CSharp,
}

/// The most characters a line has room for with the panels side by side at their widest.
const ROOM: usize = 75;

/// The line of `code` that is too long for its panel and breaks in two.
pub(crate) fn tall_line(code: &Excerpt) -> Option<usize> {
    code.code
        .lines()
        .position(|line| line.chars().count() > ROOM)
}

/// Solving a day and timing it.
static SOLVE: Pair = Pair {
    rust: Excerpt {
        file: "outbound/client/solve.rs",
        lang: "rust",
        code: "let start = Instant::now();
let solution = S::new(input)?;
let parsed_in = start.elapsed();
// ...
let part_one = solution.part_one();
let part_one = Outcome::new(part_one, start.elapsed());
// ...
let part_two = solution.part_two();
let part_two = Outcome::new(part_two, start.elapsed());",
    },
    csharp: Excerpt {
        file: "Outbound/Client/Solve.cs",
        lang: "csharp",
        code: "var timer = Stopwatch.StartNew();
var solution = T.Parse(input);
var parse = timer.Elapsed;
timer.Restart();
var one = new Outcome(Attempt(solution.PartOne), timer.Elapsed);

timer.Restart();
var two = new Outcome(Attempt(solution.PartTwo), timer.Elapsed);",
    },
};

/// Sending an answer in, once the solver has agreed with it.
static SUBMIT: Pair = Pair {
    rust: Excerpt {
        file: "inbound/solve/submission.rs",
        lang: "rust",
        code: "if !matches!(
    outcome.solver_verdict(),
    Some(SolverVerdict::Correct | SolverVerdict::Unsupported)
) {
    return Ok(outcome);
}
let verdict = send(value)?;
Ok(outcome.with_aoc_verdict(verdict))",
    },
    csharp: Excerpt {
        file: "Inbound/Solve/SolveUtils.cs",
        lang: "csharp",
        code: "// ...

if (outcome.SolverVerdict is not (SolverVerdict.Correct or SolverVerdict.Unsupported))
{
    return outcome;
}
return outcome.WithAocVerdict(await aoc.SubmitAnswer(day, part, value));",
    },
};

/// What a day has to provide, and what a part can come to.
static CONTRACT: Pair = Pair {
    rust: Excerpt {
        file: "domain/solution",
        lang: "rust",
        code: "/// One day's puzzle, parsed and ready to answer both parts.
// ...
pub trait Solution: Sized {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self>;
    fn part_one(&self) -> anyhow::Result<Answer>;
    fn part_two(&self) -> anyhow::Result<Answer>;
}

/// What one part of a puzzle produced.
// ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Value(String),
    Visual(String),
    None,
    Unwritten,
}",
    },
    csharp: Excerpt {
        file: "Domain/Solution",
        lang: "csharp",
        code: "public interface ISolution<TSelf>
    where TSelf : ISolution<TSelf>
{
    public static abstract TSelf Parse(string input);
    public Answer PartOne();
    public Answer PartTwo();
}

public abstract record Answer
{
    private Answer() { }

    public sealed record Value(string Data) : Answer;
    public sealed record Visual(string Art) : Answer;
    public sealed record None : Answer;
    public sealed record Unwritten : Answer;
    // ...
}",
    },
};

/// A step: how the running line starts in each language, and the stretch of the timeline the
/// picture plays meanwhile.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// The code on show.
    pub pair: &'static Pair,
    rust: &'static str,
    csharp: &'static str,
    /// The part of the timeline it plays.
    pub stretch: Stretch,
}

impl Step {
    /// The index of the running line, the same in both languages.
    pub(crate) fn line(&self) -> Option<usize> {
        self.pair.rust.line(self.rust, 0)
    }
}

/// A scene: what its button and its summary say, and its steps.
#[derive(Debug)]
struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

/// A step from `from` to `to` milliseconds, on the lines that start with `lines`, Rust's first.
const fn step(
    pair: &'static Pair,
    lines: (&'static str, &'static str),
    from: u32,
    to: u32,
) -> Step {
    Step {
        pair,
        rust: lines.0,
        csharp: lines.1,
        stretch: Stretch { from, to },
    }
}

/// Where the solver's word is weighed.
const VERDICT: (&str, &str) = ("Some(SolverVerdict", "if (outcome.SolverVerdict");

/// The scenes in the order they play. What the picture does when is in
/// `components/advent_demo.rs`.
static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "One puzzle",
            summary: "Rustmas and Sharpmas read the same input and land on the same answers. Here part one adds the numbers, and part two adds the two largest.",
        },
        steps: &[
            step(&SOLVE, ("let solution", "var solution"), 0, 2800),
            step(&SOLVE, ("let part_one = solution", "var one"), 2800, 7400),
            step(&SOLVE, ("let part_two = solution", "var two"), 7400, 10600),
            step(&SOLVE, ("let part_two = solution", "var two"), 10600, 15000),
        ],
    },
    Scene {
        heading: Heading {
            name: "The check",
            summary: "An independent solver works the same input. Answers it agrees with are sent in for a star. A wrong one is never sent, so there is no cooldown.",
        },
        steps: &[
            step(&SUBMIT, VERDICT, 15000, 17600),
            step(&SUBMIT, VERDICT, 17600, 21600),
            step(
                &SUBMIT,
                ("let verdict", "return outcome.With"),
                21600,
                26200,
            ),
            step(&SUBMIT, VERDICT, 26200, 29000),
            step(&SUBMIT, ("return Ok", "return outcome;"), 29000, 31400),
        ],
    },
    Scene {
        heading: Heading {
            name: "Two languages",
            summary: "Every day fills the same contract. Rust writes it as a trait and an enum, C# as an interface and sealed records.",
        },
        steps: &[
            step(
                &CONTRACT,
                ("fn new", "public static abstract"),
                31400,
                35300,
            ),
            step(
                &CONTRACT,
                ("fn part_one", "public Answer PartOne"),
                35300,
                37100,
            ),
            step(
                &CONTRACT,
                ("fn part_two", "public Answer PartTwo"),
                37100,
                39100,
            ),
            step(
                &CONTRACT,
                ("Value", "public sealed record Value"),
                39100,
                41100,
            ),
            step(
                &CONTRACT,
                ("Visual", "public sealed record Visual"),
                41100,
                42900,
            ),
            step(
                &CONTRACT,
                ("None", "public sealed record None"),
                42900,
                44700,
            ),
            step(
                &CONTRACT,
                ("Unwritten", "public sealed record Unwritten"),
                44700,
                48000,
            ),
        ],
    },
];

/// The demo on the Rustmas and Sharpmas pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Advent {}

impl Advent {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }
}

impl Script for Advent {
    const PLACES_CODE: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let moving = step.stretch.length();
        Some(Cue {
            code: &step.pair.rust,
            line: step.line(),
            moving,
            // The stretches hold their own time to read.
            reading: moving.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    /// Each excerpt with the files it quotes, kept whole in `tests/advent`: Rustmas at f7ca8ba and
    /// Sharpmas at b470ff3.
    const SOURCES: [(&Excerpt, &[&str]); 6] = [
        (&SOLVE.rust, &["solve.rs.txt"]),
        (&SOLVE.csharp, &["Solve.cs"]),
        (&SUBMIT.rust, &["submission.rs.txt"]),
        (&SUBMIT.csharp, &["SolveUtils.cs"]),
        (&CONTRACT.rust, &["mod.rs.txt", "answer.rs.txt"]),
        (&CONTRACT.csharp, &["ISolution.cs", "Answer.cs"]),
    ];

    /// Each file's git blob id in its own repository.
    const BLOBS: [(&str, &str); 8] = [
        ("solve.rs.txt", "d5074462ee135acf1bd5c75bd1857d8d7c74356d"),
        (
            "submission.rs.txt",
            "c32d9d17cb965f05edf2b6da7d8cea18e28001b8",
        ),
        ("mod.rs.txt", "df5c255e861feba294e851485026b0e9c38c6546"),
        ("answer.rs.txt", "a7770aa2a54b7581243978d6a1ad413e32de3456"),
        ("Solve.cs", "54eeba46cb94a72dd63ef2dab27c898d93a88da7"),
        ("SolveUtils.cs", "2e8dbee67e49607428c83380dccf76a98f9f53e8"),
        ("ISolution.cs", "f8d8577b7dd6f4359d13c0cd3bfe4134fc9b835f"),
        ("Answer.cs", "7010dbecf27377a08b9b49ed04796cb35fe55f4a"),
    ];

    fn source(file: &str) -> String {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/advent");
        std::fs::read_to_string(dir.join(file)).unwrap()
    }

    fn is_doc(line: &str) -> bool {
        line.trim_start().starts_with("///")
    }

    /// Whether `quoted` is `source` with the same indent taken off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source
                .iter()
                .zip(quoted)
                .all(|(source, quoted)| source.strip_prefix(indent) == Some(*quoted))
    }

    /// Checks that `code` is in `file`, in order. Doc comments and blank lines may be left out
    /// unmarked. Any other line that is missing has a `// ...` in its place.
    fn assert_quotes(code: &str, file: &str) {
        let text = source(file);
        for doc in code.lines().filter(|line| is_doc(line)) {
            assert!(text.lines().any(|line| line == doc), "not in {file}: {doc}");
        }
        let is_code = |line: &&str| !line.trim().is_empty() && !is_doc(line);
        let source: Vec<&str> = text.lines().filter(is_code).collect();
        let quoted: Vec<&str> = code.lines().filter(is_code).collect();
        let mut rest = source.as_slice();
        for run in quoted.split(|line| line.trim_start().starts_with("// ...")) {
            if run.is_empty() {
                continue;
            }
            let found = rest.windows(run.len()).position(|lines| quotes(lines, run));
            let Some(found) = found else {
                panic!("not in {file} in this order:\n{}", run.join("\n"));
            };
            rest = rest.split_at(found).1.split_at(run.len()).1;
        }
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        for (excerpt, files) in SOURCES {
            // Of two files, the first one's lines end with the first closing brace at the margin.
            let (first, second) = match (files, excerpt.code.split_once("\n}\n")) {
                ([_, _], Some((first, second))) => (format!("{first}\n}}"), Some(second)),
                _ => (excerpt.code.to_string(), None),
            };
            assert_eq!(files.len(), 1 + usize::from(second.is_some()));
            for (code, file) in [Some(first.as_str()), second]
                .into_iter()
                .flatten()
                .zip(files)
            {
                assert_quotes(code, file);
            }
        }
    }

    #[test]
    fn the_sources_are_the_files_the_repositories_hold() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/advent");
        for (file, blob) in BLOBS {
            let output = Command::new("git")
                .args(["hash-object", "--no-filters"])
                .arg(dir.join(file))
                .output()
                .unwrap();
            let id = String::from_utf8(output.stdout).unwrap();
            assert_eq!(id.trim(), blob, "{file}");
        }
        for file in SOURCES.iter().flat_map(|(_, files)| *files) {
            assert!(BLOBS.iter().any(|(known, _)| known == file), "{file}");
        }
    }

    #[test]
    fn each_step_runs_the_same_line_in_both_languages() {
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            let csharp = step.pair.csharp.line(step.csharp, 0);
            assert!(csharp.is_some(), "{}", step.csharp);
            assert_eq!(step.line(), csharp, "{} and {}", step.rust, step.csharp);
        }
    }

    #[test]
    fn each_step_starts_where_the_one_before_it_ended() {
        let mut at = 0;
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            assert_eq!(step.stretch.from, at);
            assert!(step.stretch.length() > EASE, "{:?}", step.stretch);
            at = step.stretch.to;
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line() {
        for (excerpt, _) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }
}
