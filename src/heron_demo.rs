//! The scenes of the Heron page's demo: the week the kernel kept killing it, what one count did to
//! its memory, and the fix, each step beside the lines of Heron that are behind it.

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// The download and the unpacking as they were.
static BEFORE: Excerpt = Excerpt {
    file: "outbound/tarball/mod.rs, before",
    lang: "rust",
    code: "async fn download(&self, repo: &RepoName) -> Result<Vec<u8>, CountsError> {
    // ... ask GitHub for the tarball
    let bytes = response
        .bytes()
        .await
        .map_err(|error| CountsError::Upstream(error.into()))?;
    Ok(bytes.to_vec())
}

// ... then in unpack_and_measure, where work is under /tmp
tar::Archive::new(GzDecoder::new(bytes))
    .unpack(work)",
};

/// The allocator that gives freed memory back.
static ALLOCATOR: Excerpt = Excerpt {
    file: "bin/heron.rs, after",
    lang: "rust",
    code: "/// Hands freed memory back to the OS, which glibc's malloc holds in per-thread
/// arenas after a counts measurement, keeping the process near `MemoryMax`.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;",
};

/// The download and the unpacking, by way of the disk.
static AFTER: Excerpt = Excerpt {
    file: "outbound/tarball/mod.rs, after",
    lang: "rust",
    code: "let mut file = tokio::fs::File::create(archive)
// ...
while let Some(chunk) = response
    .chunk()
    .await
    .map_err(|error| CountsError::Upstream(error.into()))?
{
    file.write_all(&chunk)
    // ...
}

// ... then in unpack_and_measure, where work is under /var/cache/heron
tar::Archive::new(GzDecoder::new(BufReader::new(file)))
    .unpack(work)",
};

/// The unit's limits and the directory it unpacks in.
static UNIT: Excerpt = Excerpt {
    file: "deploy/heron.service, after",
    lang: "text",
    code: "MemoryMax=256M
MemoryHigh=192M
# ...
CacheDirectory=heron
Environment=MEASURE_DIR=/var/cache/heron/measure",
};

/// A step: how the running line starts, with the code it is in, and the stretch of the story the
/// chart plays meanwhile.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    code: &'static Excerpt,
    line: Option<&'static str>,
    /// The part of the timeline it plays.
    pub stretch: Stretch,
}

/// A scene: what its button and its summary say, and its steps.
#[derive(Debug)]
pub(crate) struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

/// A step from `from` to `to` milliseconds.
const fn step(code: &'static Excerpt, line: Option<&'static str>, from: u32, to: u32) -> Step {
    Step {
        code,
        line,
        stretch: Stretch { from, to },
    }
}

/// The scenes in the order they play. The chart's times are in `components/heron_chart.rs`.
pub(crate) static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "The crashes",
            summary: "The kernel killed Heron several times a day for six days. It was back in five seconds each time, so UptimeRobot nearly always saw a healthy server.",
        },
        steps: &[
            step(&BEFORE, None, 0, 3000),
            step(&BEFORE, None, 3000, 4400),
            step(&BEFORE, None, 4400, 11000),
            step(&BEFORE, None, 11000, 14200),
            step(&BEFORE, None, 14200, 17400),
        ],
    },
    Scene {
        heading: Heading {
            name: "The cause",
            summary: "Counting the lines in one repo pushed it over. The tarball sat in memory twice, and `/tmp` here is RAM.",
        },
        steps: &[
            step(&BEFORE, Some("async fn download"), 17400, 20200),
            step(&BEFORE, Some(".bytes()"), 20200, 22700),
            step(&BEFORE, Some("Ok(bytes.to_vec())"), 22700, 25200),
            step(&BEFORE, Some(".unpack(work)"), 25200, 31400),
        ],
    },
    Scene {
        heading: Heading {
            name: "The fix",
            summary: "Now the tarball and its files go to disk. Heron idles near 20 MB.",
        },
        steps: &[
            step(&ALLOCATOR, Some("static ALLOCATOR"), 31400, 34600),
            step(&AFTER, Some("file.write_all"), 34600, 39400),
            step(&AFTER, Some(".unpack(work)"), 39400, 42600),
            step(&UNIT, Some("MemoryMax"), 42600, 47500),
        ],
    },
];

/// Heron's memory, before the fix and after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Heron {}

impl Heron {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }
}

impl Script for Heron {
    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let moving = step.stretch.length();
        Some(Cue {
            code: step.code,
            line: step.line.and_then(|line| step.code.line(line, 0)),
            moving,
            // The chart never stands still while it plays.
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

    /// Each excerpt with the file it quotes, kept whole in `tests/heron`, and that file's git blob
    /// id in Heron's repository: at 62b669c^, 2c7f1b6, 62b669c and 1214f5e.
    const SOURCES: [(&Excerpt, &str, &str); 4] = [
        (
            &BEFORE,
            "tarball_before.rs.txt",
            "eae8512d14689777b0e690583a1733c5d74619ca",
        ),
        (
            &ALLOCATOR,
            "heron_after.rs.txt",
            "1dcae06d094dae11f1b9a203e42af72a3e7fd4a4",
        ),
        (
            &AFTER,
            "tarball_after.rs.txt",
            "00d51ff0bd7f8395117d1d8aea4ae7e49cc2dc76",
        ),
        (
            &UNIT,
            "heron_after.service",
            "f6982333a7aebc0a960092500bbc70a4db2cabb9",
        ),
    ];

    /// Whether `line` stands for lines left out.
    fn is_gap(line: &str) -> bool {
        let line = line.trim_start();
        line.starts_with("// ...") || line.starts_with("# ...")
    }

    /// Whether `quoted` is `source` with the same indent taken off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source.iter().zip(quoted).all(|(source, quoted)| {
                source.is_empty() && quoted.is_empty()
                    || source.strip_prefix(indent) == Some(*quoted)
            })
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/heron");
        for (excerpt, file, _) in SOURCES {
            let source = std::fs::read_to_string(dir.join(file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            let quoted: Vec<&str> = excerpt.code.lines().collect();
            let mut from = 0;
            for run in quoted.split(|line| is_gap(line)) {
                let run: Vec<&str> = run
                    .iter()
                    .copied()
                    .skip_while(|line| line.is_empty())
                    .collect();
                let end = run.iter().rposition(|line| !line.is_empty());
                let Some(run) = end.map(|end| &run[..=end]) else {
                    continue;
                };
                let found = source[from..]
                    .windows(run.len())
                    .position(|lines| quotes(lines, run));
                let Some(found) = found else {
                    panic!("not in {file} in this order:\n{}", run.join("\n"));
                };
                from += found + run.len();
            }
        }
    }

    #[test]
    fn the_sources_are_the_files_heron_s_history_holds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/heron");
        for (_, file, blob) in SOURCES {
            let output = Command::new("git")
                .args(["hash-object", "--no-filters"])
                .arg(dir.join(file))
                .output()
                .unwrap();
            let id = String::from_utf8(output.stdout).unwrap();
            assert_eq!(id.trim(), blob, "{file}");
        }
    }

    #[test]
    fn every_step_s_line_is_in_its_code() {
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            if let Some(line) = step.line {
                assert!(step.code.line(line, 0).is_some(), "{line}");
            }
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
        for (excerpt, ..) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }
}
