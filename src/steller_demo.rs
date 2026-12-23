//! The Steller page's demo: three commands read by Steller's own parser, and the lines of its
//! source each step runs through.
//!
//! [`Scene::run`] gives the scene's bytes to the real `SessionReader` and records what it did
//! with every read: the bytes it held, the frames it found, the error, what stayed in the
//! buffer and the reply. The old scene runs the version from just before the split-read fix.
//! A parser doesn't say which line it is on, so [`Scene::steps`] is written by hand, and the
//! tests below hold it to the recorded run and to the source it quotes.

use std::ops::Range;

/// The value in the split scenes: with its header it makes exactly three 1 KiB reads.
const PAGE_BYTES: usize = 3040;

/// A few lines of Steller. `build.rs` highlights `code` as it does the page snippets, so `lang`
/// and `code` stay string literals. A `// ...` line stands for lines left out.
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

static READ_FRAME: Excerpt = Excerpt {
    file: "inbound/session.rs",
    lang: "rust",
    code: r#"pub fn read_frame(&mut self) -> Result<Option<Frame>, ReadHalfError> {
    loop {
        match self.reader.parse_frame() {
            Ok(frame) => return Ok(Some(frame)),
            Err(FrameError::Incomplete) => {
                if self.reader.read()? == 0 {
                    return Ok(None);
                }
            }
            Err(e) => {
                let reply = Reply::SimpleError(SimpleInner::sanitized(format!("ERR {e}")));
                self.sender.send(reply.to_bytes())?;
            }
        }
    }
}"#,
};

static READ_FRAME_BEFORE: Excerpt = Excerpt {
    file: "inbound/session.rs",
    lang: "rust",
    code: r#"pub fn get_frame(&mut self) -> Result<Option<Frame>, ReadHalfError> {
    loop {
        match self.reader.parse_frame() {
            Ok(frame) => return Ok(Some(frame)),
            Err(FrameError::Incomplete) => {
                if self.reader.read()? == 0 {
                    return Ok(None);
                }
            }
            Err(e) => {
                let reply = Reply::SimpleError(SimpleInner::sanitized(format!("ERR {e}")));
                self.sender.send(reply.to_bytes())?;
            }
        }
    }
}"#,
};

static PARSE_FRAME: Excerpt = Excerpt {
    file: "inbound/session.rs",
    lang: "rust",
    code: r"pub fn parse_frame(&mut self) -> Result<Frame, FrameError> {
    match Frame::parse_one(&self.buf) {
        Ok((frame, bytes)) => {
            let consumed = self.buf.len().saturating_sub(bytes.len());
            self.buf.drain(..consumed);
            Ok(frame)
        }
        Err(e) => {
            if !matches!(e, FrameError::Incomplete) {
                self.buf.clear();
            }
            Err(e)
        }
    }
}",
};

static PARSE_ONE: Excerpt = Excerpt {
    file: "resp/frame.rs",
    lang: "rust",
    code: r"pub fn parse_one(bytes: &[u8]) -> Result<(Frame, &[u8]), FrameError> {
    let Some((header, bytes)) = bytes.split_crlf() else {
        return Err(FrameError::Incomplete);
    };
    // ...
    let len = std::str::from_utf8(len_bytes)
        .map_err(ParseLengthError::from)?
        .parse::<usize>()
        .map_err(ParseLengthError::from)?;
    match sigil {
        b'*' => Frame::parse_array(bytes, len),
        b'$' => Frame::parse_bulk_string(bytes, len),
        _ => Err(FrameError::UnknownSigil),
    }
}",
};

static PARSE_ARRAY: Excerpt = Excerpt {
    file: "resp/frame.rs",
    lang: "rust",
    code: r"pub fn parse_array(bytes: &[u8], len: usize) -> Result<(Frame, &[u8]), FrameError> {
    let mut vec = Vec::new();
    let mut buf: &[u8] = bytes;
    for _ in 0..len {
        let (value, bytes) = Frame::parse_one(buf)?;
        vec.push(value);
        buf = bytes;
    }
    Ok((Frame::Array(vec), buf))
}",
};

static PARSE_BULK: Excerpt = Excerpt {
    file: "resp/frame.rs",
    lang: "rust",
    code: r#"pub fn parse_bulk_string(bytes: &[u8], len: usize) -> Result<(Frame, &[u8]), FrameError> {
    let Some((payload, rest)) = bytes.split_at_checked(len) else {
        return Err(FrameError::Incomplete);
    };
    if rest.len() < 2 {
        return Err(FrameError::Incomplete);
    }
    let Some(remaining) = rest.strip_prefix(b"\r\n") else {
        return Err(FrameError::MissingTerminator);
    };
    Ok((Frame::BulkString(payload.to_vec()), remaining))
}"#,
};

static PARSE_BULK_BEFORE: Excerpt = Excerpt {
    file: "resp/frame.rs",
    lang: "rust",
    code: r#"pub fn parse_bulk_string(bytes: &[u8], len: usize) -> Result<(Frame, &[u8]), FrameError> {
    let Some((payload, rest)) = bytes.split_at_checked(len) else {
        return Err(FrameError::MissingTerminator);
    };
    let Some(remaining) = rest.strip_prefix(b"\r\n") else {
        return Err(FrameError::MissingTerminator);
    };
    Ok((Frame::BulkString(payload.to_vec()), remaining))
}"#,
};

/// The most lines any excerpt has, which the code's box is sized to so it never changes height.
pub(crate) fn tallest() -> usize {
    SCENES
        .iter()
        .flat_map(|scene| scene.steps)
        .map(|step| step.code.code.lines().count())
        .max()
        .unwrap_or_default()
}

/// How far a read has got at a step. Each one shows what the ones before it do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The bytes are in the buffer.
    Arrived,
    /// The parser is on the command's first line, its length.
    Header,
    /// The parser is on this part of the command, counted from 0.
    Part(usize),
    /// The parser has just finished this part.
    Got(usize),
    /// The parser has answered.
    Returned,
    /// The session has dealt with the buffer.
    Settled,
    /// The client has its reply.
    Replied,
}

/// One line of code running.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// The function on show.
    pub code: &'static Excerpt,
    /// The start of the line that is running.
    pub line: &'static str,
    /// Which of the lines that start that way, counted from 0.
    pub nth: usize,
    /// The read it belongs to, counted from 0.
    pub read: usize,
    /// How far that read has got.
    pub stage: Stage,
}

/// A step on the first line of `code` that starts with `line`.
const fn step(code: &'static Excerpt, line: &'static str, read: usize, stage: Stage) -> Step {
    Step {
        code,
        line,
        nth: 0,
        read,
        stage,
    }
}

/// Which Steller a scene runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Version {
    /// From just before the split-read fix, where a split read is an error.
    Before,
    /// With the fix.
    After,
}

/// One command sent to Steller, and the lines that handle it.
#[derive(Debug)]
pub(crate) struct Scene {
    /// The name on its button.
    pub name: &'static str,
    /// What to watch for.
    pub summary: &'static str,
    /// The Steller that reads it.
    pub version: Version,
    /// The command's key and value, after `SET`.
    entry: fn() -> (&'static str, String),
    /// The lines, in the order they run.
    pub steps: &'static [Step],
}

const READ: &str = "if self.reader.read()? == 0 {";
const BULK_DONE: &str = "Ok((Frame::BulkString(";
const NEXT_PART: &str = "let (value, bytes) = Frame::parse_one(buf)?;";
const TAKE_LEN: &str = "let Some((payload, rest)) = bytes.split_at_checked(len) else {";
const INCOMPLETE: &str = "return Err(FrameError::Incomplete);";

/// The scenes in the order they play.
pub(crate) static SCENES: [Scene; 3] = [
    Scene {
        name: "One read",
        summary: "SET user:1 hello arrives in one read and is saved.",
        version: Version::After,
        entry: || ("user:1", "hello".to_string()),
        steps: &[
            step(&READ_FRAME, READ, 0, Stage::Arrived),
            step(&PARSE_FRAME, "match Frame::parse_one", 0, Stage::Arrived),
            step(&PARSE_ONE, "let Some((header, bytes))", 0, Stage::Header),
            step(&PARSE_ONE, "b'*' =>", 0, Stage::Header),
            step(&PARSE_ARRAY, NEXT_PART, 0, Stage::Part(0)),
            step(&PARSE_ONE, "b'$' =>", 0, Stage::Part(0)),
            step(&PARSE_BULK, BULK_DONE, 0, Stage::Got(0)),
            step(&PARSE_ARRAY, NEXT_PART, 0, Stage::Part(1)),
            step(&PARSE_BULK, BULK_DONE, 0, Stage::Got(1)),
            step(&PARSE_ARRAY, NEXT_PART, 0, Stage::Part(2)),
            step(&PARSE_BULK, BULK_DONE, 0, Stage::Got(2)),
            step(&PARSE_ARRAY, "Ok((Frame::Array(", 0, Stage::Returned),
            step(&PARSE_FRAME, "self.buf.drain(", 0, Stage::Settled),
            step(&READ_FRAME, "Ok(frame) =>", 0, Stage::Replied),
        ],
    },
    Scene {
        name: "The bug",
        summary: "A 3 KB value takes three reads. The old parser rejects the first one, and the write is lost.",
        version: Version::Before,
        entry: || ("page", "x".repeat(PAGE_BYTES)),
        steps: &[
            step(&READ_FRAME_BEFORE, READ, 0, Stage::Arrived),
            step(&PARSE_ONE, "b'*' =>", 0, Stage::Header),
            step(&PARSE_BULK_BEFORE, BULK_DONE, 0, Stage::Got(1)),
            step(&PARSE_BULK_BEFORE, TAKE_LEN, 0, Stage::Part(2)),
            step(
                &PARSE_BULK_BEFORE,
                "return Err(FrameError::MissingTerminator);",
                0,
                Stage::Returned,
            ),
            step(&PARSE_FRAME, "self.buf.clear();", 0, Stage::Settled),
            step(&READ_FRAME_BEFORE, "self.sender.send(", 0, Stage::Replied),
            step(&READ_FRAME_BEFORE, READ, 1, Stage::Arrived),
            step(&PARSE_ONE, INCOMPLETE, 1, Stage::Returned),
            step(&READ_FRAME_BEFORE, READ, 2, Stage::Arrived),
            Step {
                code: &PARSE_ONE,
                line: ".map_err(ParseLengthError::from)?",
                nth: 1,
                read: 2,
                stage: Stage::Returned,
            },
            step(&PARSE_FRAME, "self.buf.clear();", 2, Stage::Settled),
            step(&READ_FRAME_BEFORE, "self.sender.send(", 2, Stage::Replied),
        ],
    },
    Scene {
        name: "The fix",
        summary: "The same three reads. The parser waits for the rest, and the write is saved.",
        version: Version::After,
        entry: || ("page", "x".repeat(PAGE_BYTES)),
        steps: &[
            step(&READ_FRAME, READ, 0, Stage::Arrived),
            step(&PARSE_BULK, BULK_DONE, 0, Stage::Got(1)),
            step(&PARSE_BULK, TAKE_LEN, 0, Stage::Part(2)),
            step(&PARSE_BULK, INCOMPLETE, 0, Stage::Returned),
            step(
                &READ_FRAME,
                "Err(FrameError::Incomplete) =>",
                0,
                Stage::Settled,
            ),
            step(&READ_FRAME, READ, 1, Stage::Arrived),
            step(&PARSE_BULK, INCOMPLETE, 1, Stage::Returned),
            step(&READ_FRAME, READ, 2, Stage::Arrived),
            step(&PARSE_BULK, TAKE_LEN, 2, Stage::Part(2)),
            step(&PARSE_BULK, "if rest.len() < 2 {", 2, Stage::Part(2)),
            step(&PARSE_BULK, BULK_DONE, 2, Stage::Got(2)),
            step(&PARSE_ARRAY, "Ok((Frame::Array(", 2, Stage::Returned),
            step(&PARSE_FRAME, "self.buf.drain(", 2, Stage::Settled),
            step(&READ_FRAME, "Ok(frame) =>", 2, Stage::Replied),
        ],
    },
];

impl Scene {
    /// The command as a client sends it.
    fn bytes(&self) -> Vec<u8> {
        let (key, value) = (self.entry)();
        ["SET", key, value.as_str()]
            .iter()
            .fold(b"*3\r\n".to_vec(), |mut out, part| {
                out.extend_from_slice(format!("${}\r\n{part}\r\n", part.len()).as_bytes());
                out
            })
    }

    /// Reads the command with the scene's Steller.
    pub(crate) fn run(&self) -> Vec<Read> {
        match self.version {
            Version::Before => before::run(&self.bytes()),
            Version::After => after::run(&self.bytes()),
        }
    }
}

/// What Steller did with one read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Read {
    /// How many bytes arrived.
    pub len: usize,
    /// Everything in the buffer once they had.
    pub buffer: Vec<u8>,
    /// Where each part of the command the parser could finish sits in `buffer`, and its payload.
    pub parts: Vec<(Range<usize>, Vec<u8>)>,
    /// The parser's answer: `Frame`, or the name of the error.
    pub returned: String,
    /// How many bytes were still in the buffer afterward.
    pub kept: usize,
    /// What the client was sent, if anything.
    pub reply: Option<String>,
}

impl Read {
    /// The bytes the command's first line takes, its line break included.
    fn header(&self) -> Range<usize> {
        let end = self.buffer.windows(2).position(|pair| pair == b"\r\n");
        0..end.map_or(0, |at| at.saturating_add(2))
    }

    /// The bytes of part `index`: to the end of the buffer when the part hasn't all arrived.
    fn part(&self, index: usize) -> Range<usize> {
        self.parts.get(index).map_or_else(
            || {
                let start = self.parts.last().map_or(0, |(range, _)| range.end);
                start..self.buffer.len()
            },
            |(range, _)| range.clone(),
        )
    }

    /// The byte the parser couldn't get past; empty when it finished. That is the first character
    /// of a length that isn't a digit, and otherwise the last byte, with what should follow it
    /// missing.
    fn stopped(&self) -> Range<usize> {
        let at = match self.returned.as_str() {
            FRAME => return 0..0,
            "InvalidLength" => self
                .buffer
                .iter()
                .skip(1)
                .position(|byte| !byte.is_ascii_digit())
                .map_or(0, |at| at.saturating_add(1)),
            _ => self.buffer.len().saturating_sub(1),
        };
        at..at.saturating_add(1)
    }

    /// The bytes the parser is on at `stage`; empty when it is on none. It stays on the byte that
    /// stopped it for as long as the buffer holds it.
    pub(crate) fn focus(&self, stage: Stage) -> Range<usize> {
        match stage {
            Stage::Header => self.header(),
            Stage::Part(index) | Stage::Got(index) => self.part(index),
            Stage::Returned => self.stopped(),
            Stage::Settled if self.kept > 0 => self.stopped(),
            Stage::Arrived | Stage::Settled | Stage::Replied => 0..0,
        }
    }

    /// Whether the session throws away what the buffer holds because of the parser's answer.
    pub(crate) fn is_dropped(&self) -> bool {
        self.kept == 0 && self.returned != FRAME
    }

    /// The bytes of part `index`'s payload, without its length and line breaks.
    pub(crate) fn payload(&self, index: usize) -> Range<usize> {
        self.parts.get(index).map_or(0..0, |(range, payload)| {
            let end = range.end.saturating_sub(2);
            end.saturating_sub(payload.len())..end
        })
    }

    /// How many parts the parser has finished by `stage`. Thrown-away bytes take theirs along.
    pub(crate) fn finished(&self, stage: Stage) -> usize {
        match stage {
            Stage::Arrived | Stage::Header => 0,
            Stage::Part(index) => index,
            Stage::Got(index) => index.saturating_add(1),
            Stage::Settled | Stage::Replied if self.is_dropped() => 0,
            Stage::Returned | Stage::Settled | Stage::Replied => self.parts.len(),
        }
    }
}

/// What [`Read::returned`] says for a finished command.
const FRAME: &str = "Frame";

/// The name of an error's variant, off the front of its `Debug` text.
fn variant(error: &impl std::fmt::Debug) -> String {
    let text = format!("{error:?}");
    text.split_once('(')
        .map_or(text.as_str(), |(name, _)| name)
        .to_string()
}

/// Reply bytes as text, without the closing line break.
fn reply_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim_end().to_string()
}

/// A module that runs one version of Steller. The two versions are separate crates whose types
/// only share names, which is why this is a macro and not a generic.
macro_rules! runner {
    ($module:ident, $steller:ident, $doc:literal) => {
        #[doc = $doc]
        mod $module {
            use std::io::Cursor;

            use $steller::domain::cache::Cache;
            use $steller::domain::command::Command;
            use $steller::inbound::session::SessionReader;
            use $steller::resp::frame::{Frame, FrameError};
            use $steller::resp::reply::{Reply, SimpleInner};

            use super::{FRAME, Read, reply_text, variant};

            /// The parts of a command that `buffer` holds in full, each found by the parser.
            fn parts(buffer: &[u8]) -> Vec<(std::ops::Range<usize>, Vec<u8>)> {
                let mut found = Vec::new();
                let Some(at) = buffer.windows(2).position(|pair| pair == b"\r\n") else {
                    return found;
                };
                if !buffer.starts_with(b"*") {
                    return found;
                }
                let mut rest = buffer.get(at.saturating_add(2)..).unwrap_or_default();
                while let Ok((Frame::BulkString(payload), next)) = Frame::parse_one(rest) {
                    let start = buffer.len().saturating_sub(rest.len());
                    let end = buffer.len().saturating_sub(next.len());
                    found.push((start..end, payload));
                    rest = next;
                }
                found
            }

            fn error(message: &impl std::fmt::Display) -> String {
                let reply = Reply::SimpleError(SimpleInner::sanitized(format!("ERR {message}")));
                reply_text(&reply.to_bytes())
            }

            /// The reply to a finished command, run against an empty cache.
            fn reply(frame: Frame) -> Option<String> {
                match Command::try_from(frame) {
                    Ok(Command::Cache(command)) => match Cache::default().execute(&command) {
                        Ok(outcome) => Some(reply_text(&Reply::from(outcome).to_bytes())),
                        Err(e) => Some(error(&e)),
                    },
                    Ok(Command::Channel(_) | Command::Ping { .. }) => None,
                    Err(e) => Some(error(&e)),
                }
            }

            /// Reads `bytes` to the end the way a session does, one parse after every read.
            pub(super) fn run(bytes: &[u8]) -> Vec<Read> {
                let mut reader = SessionReader::new(Cursor::new(bytes.to_vec()));
                let mut reads = Vec::new();
                while let Ok(len @ 1..) = reader.read() {
                    let buffer = reader.buffered().to_vec();
                    let (returned, reply) = match reader.parse_frame() {
                        Ok(frame) => (FRAME.to_string(), reply(frame)),
                        Err(e @ FrameError::Incomplete) => (variant(&e), None),
                        Err(e) => (variant(&e), Some(error(&e))),
                    };
                    reads.push(Read {
                        len,
                        parts: parts(&buffer),
                        buffer,
                        returned,
                        kept: reader.buffered().len(),
                        reply,
                    });
                }
                reads
            }
        }
    };
}

runner!(before, steller_before, "Steller from just before the fix.");
runner!(after, steller, "Steller with the fix.");

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    fn returned(scene: &Scene) -> Vec<(usize, String, usize, Option<String>)> {
        scene
            .run()
            .into_iter()
            .map(|read| (read.len, read.returned, read.kept, read.reply))
            .collect()
    }

    #[test]
    fn the_real_parser_reads_each_scene_as_its_story_says() {
        assert_eq!(
            returned(&SCENES[0]),
            [(36, "Frame".to_string(), 0, Some("+OK".to_string()))]
        );
        assert_eq!(
            returned(&SCENES[1]),
            [
                (
                    1024,
                    "MissingTerminator".to_string(),
                    0,
                    Some("-ERR missing crlf terminator".to_string())
                ),
                (1024, "Incomplete".to_string(), 1024, None),
                (
                    1024,
                    "InvalidLength".to_string(),
                    0,
                    Some("-ERR failed to parse length: invalid digit found in string".to_string())
                ),
            ]
        );
        assert_eq!(
            returned(&SCENES[2]),
            [
                (1024, "Incomplete".to_string(), 1024, None),
                (1024, "Incomplete".to_string(), 2048, None),
                (1024, "Frame".to_string(), 0, Some("+OK".to_string())),
            ]
        );
    }

    /// The scenes drive `SessionReader` themselves so they can look at the buffer between
    /// steps. A whole session over the same bytes must send the same errors and find the same
    /// number of commands.
    macro_rules! whole_session {
        ($test:ident, $steller:ident, $port:ident, $error:ident, $next:ident, $scenes:expr) => {
            #[test]
            fn $test() {
                use $steller::domain::channels::Channels;
                use $steller::domain::command::cache::CacheCommand;
                use $steller::domain::command::outcome::CommandOutcome;
                use $steller::domain::ports::{$error, $port};
                use $steller::inbound::session::Session;

                #[derive(Clone)]
                struct Unused;
                impl $port for Unused {
                    fn execute(&self, _: &CacheCommand) -> Result<CommandOutcome, $error> {
                        Ok(CommandOutcome::Ok)
                    }
                    fn execute_logged(&self, _: CacheCommand) -> Result<CommandOutcome, $error> {
                        Ok(CommandOutcome::Ok)
                    }
                }

                for scene in $scenes {
                    let session = Session::new(
                        1,
                        Cursor::new(scene.bytes()),
                        Vec::new(),
                        Unused,
                        Channels::default(),
                    );
                    let (mut reads, writes) = session.split();
                    let mut commands = 0;
                    while reads.$next().unwrap().is_some() {
                        commands += 1;
                    }
                    drop(reads);
                    let mut errors = Vec::new();
                    while let Ok(bytes) = writes.recv() {
                        errors.push(reply_text(&bytes));
                    }
                    let run = scene.run();
                    let ours: Vec<String> = run
                        .iter()
                        .filter(|read| read.returned != FRAME)
                        .filter_map(|read| read.reply.clone())
                        .collect();
                    assert_eq!(errors, ours, "{}", scene.name);
                    let finished = run.iter().filter(|read| read.returned == FRAME).count();
                    assert_eq!(commands, finished, "{}", scene.name);
                }
            }
        };
    }

    whole_session!(
        a_whole_session_answers_as_the_fixed_scenes_do,
        steller,
        Execute,
        ExecuteError,
        read_command,
        [&SCENES[0], &SCENES[2]]
    );
    whole_session!(
        a_whole_session_answers_as_the_bug_scene_does,
        steller_before,
        CacheService,
        ServiceError,
        get_command,
        [&SCENES[1]]
    );

    #[test]
    fn the_steps_follow_what_the_parser_did() {
        for scene in &SCENES {
            let run = scene.run();
            let last = scene.steps.last().unwrap();
            assert_eq!(last.read + 1, run.len(), "{}: every read plays", scene.name);
            let mut at = 0;
            for (i, step) in scene.steps.iter().enumerate() {
                let what = format!("{} step {i}", scene.name);
                assert!(
                    step.read == at || step.read == at + 1,
                    "{what} skips a read"
                );
                if step.read > at || i == 0 {
                    assert_eq!(step.stage, Stage::Arrived, "{what} starts a read");
                }
                at = step.read;
                let read = &run[step.read];
                let line = step.code.line(step.line, step.nth);
                let line = step.code.code.lines().nth(line.unwrap()).unwrap();
                match step.stage {
                    Stage::Arrived => {}
                    Stage::Header => assert!(!read.focus(step.stage).is_empty(), "{what}"),
                    Stage::Part(part) => assert!(part <= read.parts.len(), "{what}"),
                    Stage::Got(part) => assert!(part < read.parts.len(), "{what}"),
                    Stage::Returned => {
                        let says = match read.returned.as_str() {
                            FRAME => "Ok((Frame::".to_string(),
                            "InvalidLength" => "ParseLengthError".to_string(),
                            name => format!("return Err(FrameError::{name});"),
                        };
                        assert!(line.contains(&says), "{what}: {line} is not {says}");
                    }
                    Stage::Settled => {
                        let says = match (read.returned.as_str(), read.kept) {
                            (FRAME, 0) => "self.buf.drain(",
                            ("Incomplete", 1..) => "Err(FrameError::Incomplete)",
                            (_, 0) => "self.buf.clear();",
                            other => panic!("{what}: {other:?}"),
                        };
                        assert!(line.contains(says), "{what}: {line} is not {says}");
                    }
                    Stage::Replied => {
                        assert!(read.reply.is_some(), "{what}");
                        let sent = line.contains("self.sender.send(");
                        assert_eq!(sent, read.returned != FRAME, "{what}: {line}");
                    }
                }
            }
            for (i, read) in run.iter().enumerate() {
                let replied = scene
                    .steps
                    .iter()
                    .any(|step| step.read == i && step.stage == Stage::Replied);
                assert_eq!(replied, read.reply.is_some(), "{} read {i}", scene.name);
            }
        }
    }

    /// Where cargo put the sources of the Steller at `rev`.
    fn checkout(rev: &str) -> PathBuf {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1", "--offline"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let manifest = metadata["packages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|package| package["name"] == "steller")
            .find(|package| package["source"].as_str().unwrap().contains(rev))
            .and_then(|package| package["manifest_path"].as_str())
            .unwrap();
        Path::new(manifest).parent().unwrap().to_path_buf()
    }

    /// The Steller revisions Cargo.toml pins, the fixed one first.
    fn revisions() -> (String, String) {
        let manifest = include_str!("../Cargo.toml");
        let rev = |name: &str| {
            let line = manifest.lines().find(|line| line.starts_with(name));
            let (_, rest) = line.unwrap().split_once("rev = \"").unwrap();
            rest.split_once('"').unwrap().0.to_string()
        };
        (rev("steller ="), rev("steller-before ="))
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let (after, before) = revisions();
        for scene in &SCENES {
            let root = checkout(match scene.version {
                Version::Before => &before,
                Version::After => &after,
            });
            for step in scene.steps {
                let path = root.join("src/lib").join(step.code.file);
                let source = std::fs::read_to_string(&path).unwrap();
                let source: Vec<&str> = source
                    .lines()
                    .map(|line| line.strip_prefix("    ").unwrap_or(line))
                    .collect();
                let quoted: Vec<&str> = step.code.code.lines().collect();
                for run in quoted.split(|line| line.trim() == "// ...") {
                    assert!(
                        source.windows(run.len()).any(|lines| lines == run),
                        "{} is not in {}:\n{}",
                        scene.name,
                        path.display(),
                        run.join("\n")
                    );
                }
            }
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line() {
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            let html = code_block::highlighted(step.code.code).unwrap();
            assert_eq!(html.split('\n').count(), step.code.code.lines().count());
        }
    }
}
