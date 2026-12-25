//! The Chickadee page's crash: three writes, the power going out partway through the last, and
//! the log read back.
//!
//! Chickadee's own code writes the log, holds the table and reads the log back, over a log held
//! in memory. Every record on show is read out of that log's bytes. The demo itself does what
//! `Log::write` and the replay do around those calls, and quotes the first.

use std::io::Cursor;
use std::sync::LazyLock;

use chickadee::log::{Entry, MemTable};

use crate::chickadee_demo::{self, Tile};
use crate::demo::Excerpt;

static WRITE: Excerpt = Excerpt {
    file: "log/mod.rs",
    lang: "rust",
    code: r"pub fn write(&mut self, entry: Entry) -> anyhow::Result<()> {
    self.wal_file.header_write(&entry)?;
    self.wal_file.sync_all()?;
    self.memtable.process(entry)?;
    Ok(())
}",
};

static READ_NEXT: Excerpt = Excerpt {
    file: "log/header/reader.rs",
    lang: "rust",
    code: r#"fn header_read_next(&mut self) -> anyhow::Result<Option<T>> {
    // ...
    for p in 0..bytes.len() {
        let Some(window) = bytes.get(p..) else { break };
        if let Ok((entry, len)) = HeaderDeserializer::deserialize(window) {
            let next = pos
                .checked_add(u64::try_from(p)?)
                .and_then(|n| n.checked_add(u64::try_from(len).ok()?))
                .context("entry offset overflows u64")?;
            self.seek(SeekFrom::Start(next))?;
            return Ok(Some(entry));
        }
    }
    Ok(None)
}"#,
};

static DESERIALIZE: Excerpt = Excerpt {
    file: "log/header/deserializer.rs",
    lang: "rust",
    code: r"pub(super) fn deserialize<'de, T>(value: &'de [u8]) -> Result<(T, usize), CorruptionType>
where
    T: SchemaRead<'de, DefaultConfig, Dst = T>,
{
    // ...
    let entry_bytes = rest.get(..len).ok_or(CorruptionType::NotEnoughBytes)?;
    if checksum != crc32fast::hash(entry_bytes) {
        return Err(CorruptionType::ChecksumMismatch);
    }
    // ...
}",
};

/// The writes that finish before the power goes out.
const WHOLE: [(&str, &str); 2] = [("and", "then"), ("car", "where")];

/// The write the power goes out on.
const CUT: (&str, &str) = ("dude", "sweet");

/// The part of the last record that reaches the disk: one byte in this many.
const CUT_AT: usize = 2;

/// What a step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// A write's record goes to the end of the log.
    Log,
    /// The write goes into the table, its record already in the log.
    Apply,
    /// The power goes out with a record half written, and the table goes with it.
    Crash,
    /// The log is opened again, no record read yet.
    Reopen,
    /// A record's bytes match its checksum.
    Check,
    /// The entry in a record that passed goes back into the table.
    Restore,
    /// A record has fewer bytes than its length says, and is skipped.
    Skip,
}

impl Act {
    /// The function it runs in, and the start of the line it runs.
    fn source(self) -> (&'static Excerpt, &'static str) {
        match self {
            Self::Log | Self::Crash => (&WRITE, "self.wal_file.header_write("),
            Self::Apply => (&WRITE, "self.memtable.process("),
            Self::Reopen => (&READ_NEXT, "fn header_read_next("),
            Self::Check => (&DESERIALIZE, "if checksum != crc32fast::hash("),
            Self::Restore => (&READ_NEXT, "return Ok(Some(entry));"),
            Self::Skip => (&DESERIALIZE, "let entry_bytes = rest.get(..len)"),
        }
    }
}

/// How far the replay is with a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Unread,
    Passed,
    Failed,
}

/// An entry in the log, behind its header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    /// The two bytes every record starts with, as text.
    pub magic: String,
    /// The checksum of the entry's bytes, as eight hex digits.
    pub checksum: String,
    /// How many bytes the header says the entry takes, the header's own left out.
    pub length: u32,
    /// The entry that was written.
    pub entry: Tile,
    /// The bytes of it that are in the log, header included.
    pub bytes: Vec<u8>,
    /// How many bytes the whole record takes. More than `bytes` holds when it was cut.
    pub size: usize,
    pub verdict: Verdict,
}

impl Record {
    /// Reads the header at the start of `bytes`, all of a record that is in the log. `None` when
    /// they end before the header does.
    fn new(bytes: &[u8], entry: Tile, size: usize) -> Option<Self> {
        let (magic, rest) = bytes.split_first_chunk::<2>()?;
        let (checksum, rest) = rest.split_first_chunk::<4>()?;
        let (length, _) = rest.split_first_chunk::<4>()?;
        Some(Self {
            magic: String::from_utf8(magic.to_vec()).ok()?,
            checksum: format!("{:08x}", u32::from_le_bytes(*checksum)),
            length: u32::from_le_bytes(*length),
            entry,
            bytes: bytes.to_vec(),
            size,
            verdict: Verdict::Unread,
        })
    }
}

/// What the demo shows at a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    pub act: Act,
    /// The function on show.
    pub code: &'static Excerpt,
    /// The index of the line that is running.
    pub line: Option<usize>,
    /// What happens, in a few words, with entries between backticks.
    pub says: String,
    /// The records in the log, oldest first.
    pub log: Vec<Record>,
    /// The table in memory, in its order.
    pub table: Vec<Tile>,
    /// The index in `log` of the record this step is about.
    pub on: Option<usize>,
}

/// The steps in the order they play. Empty if Chickadee fails, which the tests rule out.
pub(crate) static STEPS: LazyLock<Vec<Step>> = LazyLock::new(|| run().unwrap_or_default());

/// What the demo holds between steps.
#[derive(Default)]
struct Stage {
    log: Cursor<Vec<u8>>,
    records: Vec<Record>,
    table: MemTable,
}

impl Stage {
    /// Things as they are, at a step about record `on`.
    fn step(&self, act: Act, on: Option<usize>, says: impl Into<String>) -> Option<Step> {
        let (code, line) = act.source();
        Some(Step {
            act,
            code,
            line: code.line(line, 0),
            says: says.into(),
            log: self.records.clone(),
            table: chickadee_demo::held(&self.table)?,
            on,
        })
    }

    /// Appends `entry` to the log. Of its record's `size` bytes, only the first `kept(size)`
    /// make it.
    fn append(&mut self, entry: &Entry, kept: impl FnOnce(usize) -> usize) -> Option<()> {
        let start = self.log.get_ref().len();
        entry.append_to(&mut self.log).ok()?;
        let size = self.log.get_ref().len().checked_sub(start)?;
        self.log.get_mut().truncate(start.checked_add(kept(size))?);
        let bytes = self.log.get_ref().get(start..)?;
        let record = Record::new(bytes, Tile::new(entry, None), size)?;
        self.records.push(record);
        Some(())
    }

    /// Reads the next whole record and marks it as passed. `None` when none is left.
    fn read_next(&mut self) -> Option<Entry> {
        let entry = Entry::read_next(&mut self.log).ok()??;
        self.judge(Verdict::Passed);
        Some(entry)
    }

    /// Gives the first unread record its verdict.
    fn judge(&mut self, verdict: Verdict) {
        let mut records = self.records.iter_mut();
        if let Some(record) = records.find(|record| record.verdict == Verdict::Unread) {
            record.verdict = verdict;
        }
    }
}

/// Runs the writes, the crash and the replay.
fn run() -> Option<Vec<Step>> {
    let mut stage = Stage::default();
    let mut steps = Vec::new();

    let [first, second] = WHOLE.map(|(key, value)| Entry::set(key, value));
    stage.append(&first, |size| size)?;
    steps.push(stage.step(Act::Log, Some(0), "`and then` goes to the log first.")?);
    stage.table.process(first).ok()?;
    steps.push(stage.step(Act::Apply, Some(0), "Then `and then` goes into the table.")?);
    stage.append(&second, |size| size)?;
    stage.table.process(second).ok()?;
    steps.push(stage.step(
        Act::Apply,
        Some(1),
        "`car where` follows, log before table.",
    )?);

    let (key, value) = CUT;
    stage.append(&Entry::set(key, value), |size| size / CUT_AT)?;
    stage.table = MemTable::new();
    steps.push(stage.step(Act::Crash, Some(2), "The power dies during `dude sweet`.")?);

    stage.log.set_position(0);
    steps.push(stage.step(Act::Reopen, None, "The log is read again from the top.")?);
    let first = stage.read_next()?;
    steps.push(stage.step(Act::Check, Some(0), "`and then` matches its checksum.")?);
    stage.table.process(first).ok()?;
    steps.push(stage.step(
        Act::Restore,
        Some(0),
        "So `and then` goes back in the table.",
    )?);
    let second = stage.read_next()?;
    stage.table.process(second).ok()?;
    steps.push(stage.step(
        Act::Restore,
        Some(1),
        "`car where` passes too, and goes back.",
    )?);

    if stage.read_next().is_some() {
        return None;
    }
    stage.judge(Verdict::Failed);
    steps.push(stage.step(Act::Skip, Some(2), "`dude sweet` is cut short and skipped.")?);
    Some(steps)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    fn texts(tiles: &[Tile]) -> Vec<&str> {
        tiles.iter().map(|tile| tile.text.as_str()).collect()
    }

    /// Each step's act, the record it is about, every record's verdict and the table.
    #[test]
    fn the_steps_are_the_ones_the_story_tells() {
        use Act::*;
        use Verdict::*;

        let steps: Vec<_> = STEPS
            .iter()
            .map(|step| {
                let verdicts: Vec<Verdict> = step.log.iter().map(|r| r.verdict).collect();
                (step.act, step.on, verdicts, texts(&step.table))
            })
            .collect();
        let (and, car) = ("and then", "car where");
        assert_eq!(
            steps,
            [
                (Log, Some(0), vec![Unread], vec![]),
                (Apply, Some(0), vec![Unread], vec![and]),
                (Apply, Some(1), vec![Unread; 2], vec![and, car]),
                (Crash, Some(2), vec![Unread; 3], vec![]),
                (Reopen, None, vec![Unread; 3], vec![]),
                (Check, Some(0), vec![Passed, Unread, Unread], vec![]),
                (Restore, Some(0), vec![Passed, Unread, Unread], vec![and]),
                (
                    Restore,
                    Some(1),
                    vec![Passed, Passed, Unread],
                    vec![and, car]
                ),
                (Skip, Some(2), vec![Passed, Passed, Failed], vec![and, car]),
            ]
        );
    }

    /// A step's sentence has one line, as in the page's other scenes, and names the entry of the
    /// record it is about.
    #[test]
    fn every_step_says_what_it_shows() {
        for step in STEPS.iter() {
            assert!(step.says.len() <= 38, "{}: {}", step.says, step.says.len());
            assert!(step.line.is_some(), "{step:?}");
            if let Some(on) = step.on {
                let entry = format!("`{}`", step.log[on].entry.text);
                assert!(step.says.contains(&entry), "{}: {entry}", step.says);
            }
        }
    }

    /// The header on show is the one Chickadee wrote.
    #[test]
    fn a_whole_record_shows_its_own_bytes() {
        let last = STEPS.last().unwrap();
        for (record, (key, value)) in last.log.iter().zip(WHOLE) {
            let mut alone = Cursor::new(Vec::new());
            Entry::set(key, value).append_to(&mut alone).unwrap();
            assert_eq!(&record.bytes, alone.get_ref());
            assert_eq!(record.size, record.bytes.len());
            assert_eq!(record.magic, "CD");
            let (header, entry) = record.bytes.split_at(10);
            assert_eq!(u32::try_from(entry.len()).unwrap(), record.length);
            let checksum = u32::from_str_radix(&record.checksum, 16).unwrap();
            assert_eq!(checksum.to_le_bytes(), header[2..6]);
        }
    }

    #[test]
    fn the_cut_record_is_the_first_half_of_a_whole_one() {
        let (key, value) = CUT;
        let mut alone = Cursor::new(Vec::new());
        Entry::set(key, value).append_to(&mut alone).unwrap();
        let whole = alone.into_inner();

        for step in STEPS.iter().filter(|step| step.log.len() == 3) {
            let record = &step.log[2];
            assert_eq!(record.size, whole.len());
            assert_eq!(record.bytes, whole[..whole.len() / 2]);
            assert_eq!((record.bytes.len(), record.size), (19, 39));
            assert_eq!(record.checksum, "c14cc2f2");
            // The header made it, so what gives the record away is its length.
            let entry = record.bytes.len() - 10;
            assert!(entry < usize::try_from(record.length).unwrap());
            assert_eq!(record.magic, "CD");
        }
    }

    /// Where cargo put the source of the Chickadee that Cargo.toml pins.
    fn checkout() -> PathBuf {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1", "--offline"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let packages = metadata["packages"].as_array().unwrap();
        let chickadee = packages
            .iter()
            .find(|package| package["name"] == "chickadee");
        let manifest = chickadee.unwrap()["manifest_path"].as_str().unwrap();
        Path::new(manifest).parent().unwrap().to_path_buf()
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let root = checkout().join("src/lib");
        for code in STEPS.iter().map(|step| step.code) {
            let source = std::fs::read_to_string(root.join(code.file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            for run in code.code.split("    // ...\n") {
                let run: Vec<&str> = run.lines().collect();
                let is_there = ["", "    "].iter().any(|indent| {
                    source.windows(run.len()).any(|lines| {
                        lines
                            .iter()
                            .zip(&run)
                            .all(|(line, quoted)| line.strip_prefix(indent) == Some(quoted))
                    })
                });
                assert!(is_there, "not in {}:\n{}", code.file, run.join("\n"));
            }
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line() {
        for code in STEPS.iter().map(|step| step.code) {
            let html = code_block::highlighted(code.code).unwrap();
            assert_eq!(html.split('\n').count(), code.code.lines().count());
        }
    }
}
