//! The Chickadee page's demo: six writes, the merge that cleans up after them, and one read
//! before and after it.
//!
//! Chickadee's own table, files and merge run here, over files held in memory. Every step is
//! worked out by comparing what they hold before and after a call, so none of them is scripted.
//! What Chickadee keeps next to its disk code, `Log::get`'s loop over the files and the deletes
//! that end a compaction, the demo does itself and quotes.

use std::cmp::Reverse;
use std::io::Cursor;
use std::sync::LazyLock;

use chickadee::log::{Entry, MemTable, Merge, SSTable};

use crate::demo::Excerpt;

static PROCESS: Excerpt = Excerpt {
    file: "log/memtable.rs",
    lang: "rust",
    code: r"pub fn process(&mut self, entry: Entry) -> anyhow::Result<Option<Entry>> {
    if let Some(previous) = self.inner.get(entry.key()) {
        self.size = self.size.saturating_sub(Self::entry_size(previous)?);
    }
    self.size = self.size.saturating_add(Self::entry_size(&entry)?);
    Ok(self.inner.insert(entry.key().to_owned(), entry))
}",
};

static WRITE_TO: Excerpt = Excerpt {
    file: "log/memtable.rs",
    lang: "rust",
    code: r"pub fn write_to(&self, file: &mut (impl Write + Seek)) -> anyhow::Result<()> {
    // ...
    let mut bloom_filter = BloomFilter::new(bit_count);
    for entry in self.values() {
        file.header_write(entry)?;
        bloom_filter.insert(entry.key().as_bytes());
    }
    file.write_all(&bloom_filter)?;
    file.write_all(&u32::try_from(bit_count)?.to_le_bytes())?;
    Ok(())
}",
};

static MERGE_NEW: Excerpt = Excerpt {
    file: "log/sstable/compact.rs",
    lang: "rust",
    code: r"let mut heap: BinaryHeap<Reverse<MergeEntry>> = BinaryHeap::new();
let sstables = sstables
    .into_iter()
    .enumerate()
    .map(|(index, r)| {
        r.and_then(|mut sst| {
            if let Some(entry) = sst.read_next_entry()? {
                heap.push(Reverse(MergeEntry::new(entry, index)));
            }
            Ok(sst)
        })
    })
    .collect::<Result<Vec<_>, _>>()?;",
};

static MERGE_STEP: Excerpt = Excerpt {
    file: "log/sstable/compact.rs",
    lang: "rust",
    code: r"pub fn step(&mut self, memtable: &mut MemTable) -> anyhow::Result<bool> {
    let Some(Reverse(MergeEntry {
        entry,
        table_index: index,
    })) = self.heap.pop()
    else {
        return Ok(false);
    };
    if let Some(entry) = self.sstables[index].read_next_entry()? {
        self.heap.push(Reverse(MergeEntry::new(entry, index)));
    }
    // Equal keys pop together, newest file first, so a repeat of this key is stale.
    if self.previous_key.as_ref().is_some_and(|p| p == entry.key()) {
        return Ok(true);
    }
    self.previous_key = Some(entry.key().to_owned());
    if matches!(entry, Entry::Set { .. }) {
        memtable.process(entry)?;
    }
    Ok(true)
}",
};

static REMOVE: Excerpt = Excerpt {
    file: "log/sstable/compact.rs",
    lang: "rust",
    code: r"fn remove_originals(newest_first: &[PathBuf]) -> io::Result<()> {
    for path in newest_first.iter().rev() {
        fs::remove_file(path)?;
    }
    Ok(())
}",
};

static GET: Excerpt = Excerpt {
    file: "log/mod.rs",
    lang: "rust",
    code: r"pub fn get(&self, key: impl AsRef<str>) -> anyhow::Result<Option<Entry>> {
    // ...
    for dir_entry in dir_entries {
        let Some(mut sstable) = SSTable::from_path(dir_entry.path())? else {
            continue;
        };
        if sstable.may_contain(key.as_ref()) {
            while let Some(entry) = sstable.read_next_entry()? {
                if entry.key() == key.as_ref() {
                    return match entry {
                        Entry::Set { .. } => Ok(Some(entry)),
                        Entry::Delete { .. } => Ok(None),
                    };
                }
            }
        }
    }
    Ok(None)
}",
};

/// The writes, in the order they come, one list for each time the table is flushed. No value is
/// a delete.
const WRITES: [&[(&str, Option<&str>)]; 3] = [
    &[("car", Some("where")), ("and", Some("then"))],
    &[("dude", Some("sweet")), ("rubiks", Some("cube"))],
    &[("hail", Some("zoltan")), ("car", None)],
];

/// The key the last scene looks up: in the oldest file, so a read has to get past the others.
const WANTED: &str = "and";

/// What a step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// The first writes wait.
    Wait,
    /// The first waiting write goes into the table.
    Write,
    /// The table becomes a file, and the next writes come up.
    Flush,
    /// Every file's first entry goes into the heap.
    Fill,
    /// The smallest key comes off the heap.
    Pop,
    /// The file that key came from puts its next entry in.
    Refill,
    /// The entry off the heap goes into the merged table.
    Keep,
    /// It is an older version of the key before it, and goes nowhere.
    Stale,
    /// It says its key is deleted, and goes nowhere.
    Deleted,
    /// The merged table becomes a file.
    Save,
    /// The files that were merged are deleted.
    Remove,
    /// A read starts on the newest file.
    Ask,
    /// A file's filter says it doesn't have the key.
    RuledOut,
    /// The key turns up.
    Found,
}

impl Act {
    /// Whether it is part of a read.
    pub(crate) fn is_read(self) -> bool {
        matches!(self, Self::Ask | Self::RuledOut | Self::Found)
    }

    /// The function it runs in, and the start of the line it runs.
    fn source(self) -> (&'static Excerpt, &'static str) {
        match self {
            Self::Wait => (&PROCESS, "pub fn process("),
            Self::Write => (&PROCESS, "Ok(self.inner.insert("),
            Self::Flush | Self::Save => (&WRITE_TO, "file.header_write("),
            Self::Fill => (&MERGE_NEW, "heap.push("),
            Self::Pop => (&MERGE_STEP, "})) = self.heap.pop()"),
            Self::Refill => (&MERGE_STEP, "self.heap.push("),
            Self::Keep => (&MERGE_STEP, "memtable.process("),
            Self::Stale => (&MERGE_STEP, "return Ok(true);"),
            Self::Deleted => (&MERGE_STEP, "if matches!(entry, Entry::Set"),
            Self::Remove => (&REMOVE, "fs::remove_file("),
            Self::Ask => (&GET, "for dir_entry in dir_entries {"),
            Self::RuledOut => (&GET, "if sstable.may_contain("),
            Self::Found => (&GET, "Entry::Set { .. } =>"),
        }
    }
}

/// What an entry does to its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Set,
    Delete,
    /// A read's, over the key it wants.
    Get,
}

impl Command {
    /// The word over the entry's own.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Delete => "del",
            Self::Get => "get",
        }
    }
}

/// An entry on its way through the demo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tile {
    /// What it does to its key.
    pub command: Command,
    pub key: String,
    /// What it shows: "and then", or a key alone when it is deleted or a read wants it.
    pub text: String,
    /// The number of the file it is in, or was read from.
    pub file: Option<usize>,
}

impl Tile {
    pub(crate) fn new(entry: &Entry, file: Option<usize>) -> Self {
        let key = entry.key();
        let command = entry.value().map_or(Command::Delete, |_| Command::Set);
        Self {
            command,
            key: key.to_string(),
            text: entry
                .value()
                .map_or_else(|| key.to_string(), |value| format!("{key} {value}")),
            file,
        }
    }
}

/// The write of `value` to `key`, or the delete of it.
fn entry((key, value): (&str, Option<&str>)) -> Entry {
    value.map_or_else(|| Entry::delete(key), |value| Entry::set(key, value))
}

/// A bit of a file's bloom filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bit {
    /// Whether a key in the file turned it on.
    pub is_on: bool,
    /// Whether [`WANTED`] picks it.
    pub is_picked: bool,
}

/// The bits of the filter in `sstable`, and the ones [`WANTED`] picks in it.
fn filter(sstable: &SSTable<File<'_>>) -> Vec<Bit> {
    let picked: Vec<usize> = sstable.filter_positions(WANTED).collect();
    sstable
        .filter_bits()
        .enumerate()
        .map(|(at, is_on)| Bit {
            is_on,
            is_picked: picked.contains(&at),
        })
        .collect()
}

/// A file of sorted entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stored {
    /// Its number. A higher one is newer.
    pub number: usize,
    /// Its entries in the order they are written.
    pub tiles: Vec<Tile>,
    /// Everything in it, headers and filter included.
    pub bytes: Vec<u8>,
    /// How many of its entries were read.
    pub read: usize,
    /// Its bloom filter.
    pub filter: Vec<Bit>,
    /// Whether a read has put its key to the filter.
    pub is_asked: bool,
    /// Whether it has been deleted.
    pub is_gone: bool,
}

/// What the demo shows at a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    pub act: Act,
    /// The function on show.
    pub code: &'static Excerpt,
    /// The index of the line that is running.
    pub line: Option<usize>,
    /// What happens, in a few words, with keys and entries between backticks.
    pub says: String,
    /// The entry being dealt with: the next write, the one off the heap, or the key a read wants.
    pub current: Option<Tile>,
    /// The writes after it, the heap from its smallest key up, or a read's answer.
    pub waiting: Vec<Tile>,
    /// The table in memory, in its order.
    pub table: Vec<Tile>,
    pub files: Vec<Stored>,
    /// The number of the file this step is about.
    pub on: Option<usize>,
    /// How many files the read has opened.
    pub opened: usize,
}

/// A few steps that belong together.
#[derive(Debug)]
pub(crate) struct Scene {
    /// The name on its button.
    pub name: &'static str,
    /// What to watch for.
    pub summary: &'static str,
    pub steps: Vec<Step>,
}

/// The scenes in the order they play. None if Chickadee fails, which the tests rule out.
pub(crate) static SCENES: LazyLock<Vec<Scene>> = LazyLock::new(|| run().unwrap_or_default());

/// A file held in memory.
type File<'bytes> = Cursor<&'bytes [u8]>;

/// Opens `bytes` the way Chickadee opens a file. `None` when it can't be read or holds no entry.
fn open(bytes: &[u8]) -> Option<SSTable<File<'_>>> {
    SSTable::from_file(Cursor::new(bytes)).ok().flatten()
}

/// `table` as the file it would be flushed to.
fn written(table: &MemTable, number: usize) -> Option<Stored> {
    let mut file = Cursor::new(Vec::new());
    table.write_to(&mut file).ok()?;
    let bytes = file.into_inner();
    let mut tiles = Vec::new();
    let mut bits = Vec::new();
    if let Some(mut sstable) = open(&bytes) {
        bits = filter(&sstable);
        while let Some(entry) = sstable.read_next_entry().ok()? {
            tiles.push(Tile::new(&entry, Some(number)));
        }
    }
    Some(Stored {
        number,
        tiles,
        bytes,
        read: 0,
        filter: bits,
        is_asked: false,
        is_gone: false,
    })
}

/// What `table` holds, read back out of the file it would be flushed to.
pub(crate) fn held(table: &MemTable) -> Option<Vec<Tile>> {
    let mut tiles = written(table, 0)?.tiles;
    for tile in &mut tiles {
        tile.file = None;
    }
    Some(tiles)
}

/// What the demo holds between steps.
#[derive(Default)]
struct Stage {
    current: Option<Tile>,
    waiting: Vec<Tile>,
    table: Vec<Tile>,
    files: Vec<Stored>,
    opened: usize,
}

impl Stage {
    /// The step that leaves things as they are.
    fn step(&self, act: Act, on: Option<usize>, says: impl Into<String>) -> Step {
        let (code, line) = act.source();
        Step {
            act,
            code,
            line: code.line(line, 0),
            says: says.into(),
            current: self.current.clone(),
            waiting: self.waiting.clone(),
            table: self.table.clone(),
            files: self.files.clone(),
            on,
            opened: self.opened,
        }
    }

    /// Brings up the writes of batch `index`.
    fn bring(&mut self, index: usize) {
        let batch = WRITES.get(index).copied().unwrap_or_default();
        let mut writes = batch.iter().map(|&write| Tile::new(&entry(write), None));
        self.current = writes.next();
        self.waiting = writes.collect();
    }

    /// The next of the waiting entries becomes the current one.
    fn advance(&mut self) {
        let mut waiting = std::mem::take(&mut self.waiting).into_iter();
        self.current = waiting.next();
        self.waiting = waiting.collect();
    }

    /// Puts the key a read wants to the filter of file `number`.
    fn ask(&mut self, number: usize) {
        if let Some(file) = self.files.iter_mut().find(|file| file.number == number) {
            file.is_asked = true;
        }
    }

    /// Marks the next entry of file `number` as read.
    fn read(&mut self, number: usize) {
        if let Some(file) = self.files.iter_mut().find(|file| file.number == number) {
            file.read = file.read.saturating_add(1);
        }
    }
}

/// The writes and the files they end up in.
fn write(stage: &mut Stage) -> Option<Vec<Step>> {
    stage.bring(0);
    let mut steps = vec![stage.step(Act::Wait, None, "Writes come in any order.")];
    for (number, writes) in WRITES.iter().enumerate() {
        let mut table = MemTable::new();
        for &(key, value) in *writes {
            let says = match value {
                Some(value) => format!("`{key} {value}` joins the sorted table."),
                None => format!("Deleting `{key}` writes an entry too."),
            };
            table.process(entry((key, value))).ok()?;
            stage.table = held(&table)?;
            stage.advance();
            steps.push(stage.step(Act::Write, None, says));
        }
        stage.files.push(written(&table, number)?);
        stage.table.clear();
        stage.bring(number.saturating_add(1));
        let says = format!("The table becomes file {number}.");
        steps.push(stage.step(Act::Flush, Some(number), says));
    }
    Some(steps)
}

/// The heap from its smallest key up, equal keys newest file first, as they come off it.
fn heap(merge: &Merge<File<'_>>, files: usize) -> Vec<Tile> {
    let newest = files.saturating_sub(1);
    let mut heads: Vec<Tile> = merge
        .heads()
        .map(|(index, entry)| Tile::new(entry, newest.checked_sub(index)))
        .collect();
    heads.sort_by(|a, b| (&a.key, Reverse(a.file)).cmp(&(&b.key, Reverse(b.file))));
    heads
}

/// The merge of every file in `stage` into one.
fn compact(stage: &mut Stage) -> Option<Vec<Step>> {
    let sources: Vec<Vec<u8>> = stage.files.iter().map(|file| file.bytes.clone()).collect();
    let mut sstables = Vec::new();
    for bytes in sources.iter().rev() {
        sstables.extend(open(bytes).map(Ok));
    }
    let mut merge = Merge::new(sstables).ok()?;
    let mut merged = MemTable::new();
    let mut dropped = Vec::new();
    stage.current = None;
    stage.waiting = heap(&merge, sources.len());
    for number in 0..sources.len() {
        stage.read(number);
    }
    let says = "Each file puts in its first entry.";
    let mut steps = vec![stage.step(Act::Fill, None, says)];
    while merge.step(&mut merged).ok()? {
        stage.advance();
        let out = stage.current.clone()?;
        let is_tied = stage
            .waiting
            .first()
            .is_some_and(|next| next.key == out.key);
        let says = if is_tied {
            format!("`{}` comes from the newer file first.", out.key)
        } else {
            format!("`{}` is the smallest key.", out.key)
        };
        steps.push(stage.step(Act::Pop, None, says));

        let heads = heap(&merge, sources.len());
        if heads.len() > stage.waiting.len() {
            stage.waiting = heads;
            let number = out.file?;
            stage.read(number);
            let says = format!("File {number} adds its next entry.");
            steps.push(stage.step(Act::Refill, Some(number), says));
        }

        let table = held(&merged)?;
        if table.len() > stage.table.len() {
            stage.table = table;
            stage.current = None;
            steps.push(stage.step(Act::Keep, None, format!("`{}` is kept.", out.text)));
        } else if stage
            .table
            .iter()
            .chain(&dropped)
            .any(|tile| tile.key == out.key)
        {
            let says = format!("`{}` is older, so it drops out.", out.text);
            steps.push(stage.step(Act::Stale, None, says));
        } else {
            let says = format!("`{}` is deleted, so it drops out.", out.key);
            dropped.push(out);
            steps.push(stage.step(Act::Deleted, None, says));
        }
        stage.current = None;
    }

    let number = sources.len();
    stage.files.push(written(&merged, number)?);
    stage.table.clear();
    let says = format!("The table becomes file {number}.");
    steps.push(stage.step(Act::Save, Some(number), says));
    for file in &mut stage.files {
        file.is_gone = file.number != number;
    }
    steps.push(stage.step(Act::Remove, None, "The three old files are deleted."));
    Some(steps)
}

/// A read of [`WANTED`] from the files in `stage`, newest first, as `Log::get` does it.
fn read(stage: &mut Stage, says: &str) -> Option<Vec<Step>> {
    stage.opened = 0;
    let newest = stage.files.last()?.number;
    let mut steps = vec![stage.step(Act::Ask, Some(newest), says)];
    let files = stage.files.clone();
    for Stored { number, bytes, .. } in files.iter().filter(|file| !file.is_gone).rev() {
        let Some(mut sstable) = open(bytes) else {
            continue;
        };
        stage.opened = stage.opened.saturating_add(1);
        stage.ask(*number);
        if !sstable.may_contain(WANTED) {
            let says = format!("File {number}'s filter rules `{WANTED}` out.");
            steps.push(stage.step(Act::RuledOut, Some(*number), says));
            continue;
        }
        while let Some(entry) = sstable.read_next_entry().ok()? {
            if entry.key() == WANTED {
                stage.waiting = vec![Tile::new(&entry, Some(*number))];
                let took = match stage.opened {
                    1 => "one file".to_string(),
                    count => format!("{count} files"),
                };
                let says = format!("File {number} has `{WANTED}`. It took {took}.");
                steps.push(stage.step(Act::Found, Some(*number), says));
                return Some(steps);
            }
        }
    }
    None
}

/// Runs everything, start to finish.
fn run() -> Option<Vec<Scene>> {
    let mut stage = Stage::default();
    let writes = write(&mut stage)?;
    let before = stage.files.clone();
    let merge = compact(&mut stage)?;
    let after = stage.files.clone();

    let mut stage = Stage {
        current: Some(Tile {
            command: Command::Get,
            key: WANTED.to_string(),
            text: WANTED.to_string(),
            file: None,
        }),
        files: before,
        ..Stage::default()
    };
    let mut reads = read(&mut stage, "The newest file is opened first.")?;
    stage.files = after;
    // The files that are gone leave the page as the first read left them.
    for file in &mut stage.files {
        file.is_asked = file.is_gone;
    }
    stage.waiting.clear();
    reads.extend(read(&mut stage, "The same read, after the merge.")?);

    Some(vec![
        Scene {
            name: "Writes",
            summary: "Writes land in a table in memory. A flush makes it a file.",
            steps: writes,
        },
        Scene {
            name: "The merge",
            summary: "A heap hands over the smallest key. Old and deleted entries drop out.",
            steps: merge,
        },
        Scene {
            name: "A read",
            summary: "Looking up `and` opens three files before the merge, and one after it.",
            steps: reads,
        },
    ])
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

    fn steps() -> impl Iterator<Item = &'static Step> {
        SCENES.iter().flat_map(|scene| &scene.steps)
    }

    #[test]
    fn the_steps_are_the_ones_the_story_tells() {
        use Act::*;

        let acts: Vec<Vec<Act>> = SCENES
            .iter()
            .map(|scene| scene.steps.iter().map(|step| step.act).collect())
            .collect();
        assert_eq!(
            acts,
            [
                vec![
                    Wait, Write, Write, Flush, Write, Write, Flush, Write, Write, Flush
                ],
                vec![
                    Fill, Pop, Refill, Keep, Pop, Refill, Deleted, Pop, Stale, Pop, Refill, Keep,
                    Pop, Keep, Pop, Keep, Save, Remove
                ],
                vec![Ask, RuledOut, RuledOut, Found, Ask, Found],
            ]
        );
    }

    /// Chickadee on a real disk, given the same writes, leaves the same files, and answers the
    /// same reads.
    #[test]
    fn a_native_run_leaves_the_same_files() {
        use chickadee::log::Log;

        let root = std::env::temp_dir().join(format!("chickadee-demo-{}", std::process::id()));
        let tables = root.join("sstables");
        let stored = || {
            let mut paths: Vec<PathBuf> = std::fs::read_dir(&tables)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            paths.sort();
            paths
                .iter()
                .map(|path| {
                    let number = path.file_stem().unwrap().to_str().unwrap();
                    (number.parse().unwrap(), std::fs::read(path).unwrap())
                })
                .collect::<Vec<(usize, Vec<u8>)>>()
        };
        let shown = |step: &Step| {
            step.files
                .iter()
                .filter(|file| !file.is_gone)
                .map(|file| (file.number, file.bytes.clone()))
                .collect::<Vec<_>>()
        };

        let mut log = Log::new(&root, root.join("wal"), &tables, true).unwrap();
        for writes in WRITES {
            for &write in writes {
                log.write(entry(write)).unwrap();
            }
            log.flush().unwrap();
        }
        assert_eq!(stored(), shown(SCENES[0].steps.last().unwrap()));
        let before = log.get(WANTED).unwrap().unwrap();
        log.compact().unwrap();
        assert_eq!(stored(), shown(SCENES[1].steps.last().unwrap()));
        let after = log.get(WANTED).unwrap().unwrap();
        std::fs::remove_dir_all(&root).unwrap();

        let sizes: Vec<usize> = SCENES[1]
            .steps
            .last()
            .unwrap()
            .files
            .iter()
            .map(|file| file.bytes.len())
            .collect();
        assert_eq!(sizes, [82, 86, 72, 165]);
        let answers: Vec<&Step> = SCENES[2]
            .steps
            .iter()
            .filter(|step| step.act == Act::Found)
            .collect();
        assert_eq!(texts(&answers[0].waiting), [Tile::new(&before, None).text]);
        assert_eq!(texts(&answers[1].waiting), [Tile::new(&after, None).text]);
        assert_eq!([answers[0].opened, answers[1].opened], [3, 1]);
    }

    #[test]
    fn the_merge_takes_the_smallest_key_and_drops_what_is_old_or_deleted() {
        let steps = &SCENES[1].steps;
        let of = |act: Act| -> Vec<&str> {
            steps
                .iter()
                .filter(|step| step.act == act)
                .filter_map(|step| step.current.as_ref())
                .map(|tile| tile.text.as_str())
                .collect()
        };
        assert_eq!(
            of(Act::Pop),
            [
                "and then",
                "car",
                "car where",
                "dude sweet",
                "hail zoltan",
                "rubiks cube"
            ]
        );
        assert_eq!(of(Act::Stale), ["car where"]);
        assert_eq!(of(Act::Deleted), ["car"]);
        for step in steps {
            assert!(step.waiting.is_sorted_by(|a, b| a.key <= b.key), "{step:?}");
        }
        let merged = steps.last().unwrap().files.last().unwrap();
        assert_eq!(
            texts(&merged.tiles),
            ["and then", "dude sweet", "hail zoltan", "rubiks cube"]
        );
    }

    /// The bits on show rule a file out exactly when Chickadee does.
    #[test]
    fn a_file_is_ruled_out_when_a_bit_the_key_picks_is_off() {
        let asked: Vec<(usize, bool)> = SCENES[2]
            .steps
            .iter()
            .filter(|step| step.act != Act::Ask)
            .map(|step| {
                let on = step.on.unwrap();
                let file = step.files.iter().find(|file| file.number == on).unwrap();
                assert!(file.is_asked, "{step:?}");
                let has_off = file.filter.iter().any(|bit| bit.is_picked && !bit.is_on);
                assert_eq!(has_off, step.act == Act::RuledOut, "{step:?}");
                let sstable = open(&file.bytes).unwrap();
                assert_eq!(has_off, !sstable.may_contain(WANTED));
                (on, has_off)
            })
            .collect();
        assert_eq!(asked, [(2, true), (1, true), (0, false), (3, false)]);
    }

    /// A filter has ten bits for each key in its file, and a file nobody asked shows no picks.
    #[test]
    fn every_filter_on_show_has_ten_bits_a_key() {
        for step in steps() {
            for file in &step.files {
                assert_eq!(file.filter.len(), 10 * file.tiles.len(), "{file:?}");
            }
        }
        let first = SCENES[2].steps.first().unwrap();
        assert!(first.files.iter().all(|file| !file.is_asked));
    }

    /// The state has four places across, and what happens has one line.
    #[test]
    fn every_step_fits_its_places() {
        for step in steps() {
            assert!(step.waiting.len() <= 3, "{step:?}");
            assert!(step.table.len() <= 4, "{step:?}");
            assert!(step.files.iter().all(|file| file.number < 4), "{step:?}");
            assert!(step.says.len() <= 38, "{}: {}", step.says, step.says.len());
            assert!(step.line.is_some(), "{step:?}");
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
        for code in steps().map(|step| step.code) {
            let source = std::fs::read_to_string(root.join(code.file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            for run in code.code.split("    // ...\n") {
                let run: Vec<&str> = run.lines().collect();
                let is_there = ["", "    ", "        "].iter().any(|indent| {
                    source.windows(run.len()).any(|lines| {
                        lines.iter().zip(&run).all(|(line, quoted)| {
                            line.strip_prefix(indent) == Some(quoted)
                                || (line.is_empty() && quoted.is_empty())
                        })
                    })
                });
                assert!(is_there, "not in {}:\n{}", code.file, run.join("\n"));
            }
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line() {
        for code in steps().map(|step| step.code) {
            let html = code_block::highlighted(code.code).unwrap();
            assert_eq!(html.split('\n').count(), code.code.lines().count());
        }
    }
}
