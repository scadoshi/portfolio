use std::cmp::Ordering;
use std::collections::BTreeSet;

use dioxus::prelude::*;
use orangui::icons::{ARROW_DOWN, ARROW_LEFT, ARROW_UP, ExternalArrow};

use crate::chickadee_crash;
use crate::chickadee_demo::{self, Act, Command, SCENES, Step, Stored, Tile};
use crate::components::chickadee_crash::{self as crash, Crash};
use crate::components::demo_motion::{
    Arrow, Change, Characters, Entrance, aim, byte_count, hand_over, use_count, use_moves,
};
use crate::components::demo_player::{Cue, Heading, Place, Player, Script};
use crate::components::layers::{Laid, use_layers};

/// How many places each row has.
const PLACES: usize = 4;
/// How long after one entry the next sets off, in milliseconds.
const NEXT: u32 = 90;
/// How long new writes let the flushed table leave first, in milliseconds.
const AFTER_FLUSH: u32 = 620;

/// The index of the crash among the scenes, between the writes and the merge.
const CRASH: usize = 1;

/// A scene of the demo.
#[derive(Clone, Copy, Debug)]
enum Scene {
    /// Entries on their way from the table into files.
    Files(&'static chickadee_demo::Scene),
    /// The log bringing back what a crash took.
    Crash(&'static [chickadee_crash::Step]),
}

impl Scene {
    fn at(index: usize) -> Option<Self> {
        let files = match index.cmp(&CRASH) {
            Ordering::Less => index,
            Ordering::Equal => return Some(Self::Crash(&chickadee_crash::STEPS)),
            Ordering::Greater => index.checked_sub(1)?,
        };
        SCENES.get(files).map(Self::Files)
    }

    /// What step `index` shows.
    fn shown(self, index: usize) -> Option<Shown> {
        let before = index.checked_sub(1);
        Some(match self {
            Self::Files(scene) => Shown::Files {
                step: scene.steps.get(index)?,
                last: before.and_then(|before| scene.steps.get(before)),
            },
            Self::Crash(steps) => Shown::Crash {
                step: steps.get(index)?,
                last: before.and_then(|before| steps.get(before)),
            },
        })
    }
}

/// One step and the one before it in its scene.
#[derive(Clone, Copy, Debug)]
enum Shown {
    Files {
        step: &'static Step,
        last: Option<&'static Step>,
    },
    Crash {
        step: &'static chickadee_crash::Step,
        last: Option<&'static chickadee_crash::Step>,
    },
}

impl Shown {
    fn says(self) -> &'static str {
        match self {
            Self::Files { step, .. } => &step.says,
            Self::Crash { step, .. } => &step.says,
        }
    }
}

/// The Chickadee page's demo, as the player asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chickadee {}

impl Script for Chickadee {
    fn scene(index: usize) -> Option<Heading> {
        Some(match Scene::at(index)? {
            Scene::Files(scene) => Heading {
                name: scene.name,
                summary: scene.summary,
            },
            Scene::Crash(_) => Heading {
                name: "A crash",
                summary: "A write goes to the log on disk before the table. A crash only loses the table.",
            },
        })
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let now = match Scene::at(scene)?.shown(step)? {
            Shown::Files { step, .. } => step,
            Shown::Crash { step, .. } => {
                let (moving, reading) = crash::times(step.act);
                return Some(Cue {
                    code: step.code,
                    line: step.line,
                    moving,
                    reading,
                });
            }
        };
        let (moving, reading) = match now.act {
            Act::Wait | Act::Fill => (1000, 3000),
            Act::Ask => (1000, 2400),
            Act::Pop | Act::Refill => (600, 900),
            Act::Write | Act::Keep => (600, 1000),
            Act::Stale | Act::Deleted => (1100, 1500),
            Act::RuledOut => (800, 1500),
            Act::Flush => (1300, 1700),
            Act::Save | Act::Remove | Act::Found => (1300, 2400),
        };
        Some(Cue {
            code: now.code,
            line: now.line,
            moving,
            reading,
        })
    }
}

/// How an entry stands in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    Plain,
    /// It was just taken off the heap.
    Picked,
    /// It was read or ruled out, and its text is muted.
    Spent,
    /// It is struck out and falls away.
    Dropped,
    /// A line goes through it, and it stays.
    Struck,
    /// It fades out.
    Leaving,
}

/// Where an entry comes from when it joins the page.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum From {
    /// It is just there.
    Nowhere,
    /// The right end of the row, this many milliseconds after the step starts.
    Right(u32),
    /// The element with this `data-place`, after that many milliseconds.
    Place(String, u32),
    /// The same, for an entry in a file or the log. It has no fill there and gets one on the way.
    File(String, u32),
}

/// An entry in the place it has now. Where it came from only counts when it joins the page.
#[component]
pub(super) fn Entry(tile: Tile, look: Look, from: From) -> Element {
    let moves = use_moves();
    let from = use_hook(|| if moves { from } else { From::Nowhere });
    let (class, style) = match &from {
        From::Nowhere => ("", String::new()),
        From::Right(wait) => ("demo-enter", format!("--demo-wait: {wait}ms")),
        // The flight sets its own style once it knows how far it goes.
        From::Place(..) => ("demo-flight", String::new()),
        From::File(..) => ("demo-flight demo-fills", String::new()),
    };
    let look_class = match look {
        Look::Plain => "",
        Look::Picked => "demo-picked",
        Look::Spent => "demo-spent",
        Look::Dropped => "demo-dropped",
        Look::Struck => "demo-struck",
        Look::Leaving => "demo-leaving",
    };
    let is_out = matches!(look, Look::Dropped | Look::Leaving);
    let entrance = if look == Look::Dropped {
        Entrance::Fall
    } else {
        Entrance::Still
    };
    let Tile { command, text, .. } = tile;
    let word = command.map(Command::word);
    let label = word.map_or_else(|| text.clone(), |word| format!("{word} {text}"));
    rsx! {
        div {
            class,
            style: (!style.is_empty()).then_some(style),
            onmounted: move |event| {
                if let From::Place(place, wait) | From::File(place, wait) = &from {
                    let source = format!(".layer:not(.layer-out) [data-place='{place}']");
                    aim(&event, &source, *wait);
                    // A file keeps the entry it hands out.
                    if matches!(from, From::File(..)) {
                        hand_over(&event, &source, *wait);
                    }
                }
            },
            div {
                class: "demo-entry {look_class}",
                role: "img",
                aria_label: "{label}",
                aria_hidden: is_out.then_some("true"),
                if let Some(word) = word {
                    span {
                        class: "demo-command",
                        class: if command == Some(Command::Delete) { "demo-error" },
                        Letters { text: word, entrance }
                    }
                }
                span {
                    Letters { text, entrance }
                }
            }
        }
    }
}

/// A line of an entry, each letter in a box of its own so it can fall.
#[component]
fn Letters(text: String, entrance: Entrance) -> Element {
    let total = text.chars().count();
    rsx! {
        Characters { text, first: 0, total, entrance, bad: None }
    }
}

/// An entry, its place in the row, how it stands there and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Seat {
    pub at: usize,
    pub tile: Tile,
    pub look: Look,
    pub from: From,
}

/// A row of places with entries in them. An entry that changes its place slides there.
#[component]
pub(super) fn Seats(name: &'static str, seats: Vec<Seat>) -> Element {
    rsx! {
        dd { class: "demo-seats",
            for at in 0..PLACES {
                span { key: "{at}", class: "demo-well", "data-place": "{name}-{at}" }
            }
            for Seat { at, tile, look, from } in seats {
                div {
                    key: "{tile.file:?}-{tile.text}",
                    class: "demo-seat",
                    style: "--demo-at: {at}",
                    Entry { tile, look, from }
                }
            }
        }
    }
}

/// A file: its number, its size, and a block as tall as the entries in it. The block of a new one
/// grows while its entries fly down from the table.
#[component]
fn FileBlock(file: Stored, is_on: bool, is_ruled_out: bool, is_new: bool) -> Element {
    let grows = use_moves() && use_hook(|| is_new);
    let size = file.bytes.len();
    let number = file.number;
    rsx! {
        div {
            class: "demo-seat demo-stored",
            class: if file.is_gone { "demo-toppled" },
            class: if is_ruled_out { "demo-refuses" },
            style: "--demo-at: {number}",
            aria_hidden: file.is_gone.then_some("true"),
            div { class: "demo-stored-name", class: if grows { "demo-appear" },
                "File {number}"
                br {}
                "{byte_count(size)}"
            }
            div {
                class: "demo-block-of",
                class: if is_on { "demo-block-on" },
                class: if grows { "demo-grow" },
                for (i, tile) in file.tiles.into_iter().enumerate() {
                    div { key: "{i}", "data-place": "file-{number}-{i}",
                        Entry {
                            tile,
                            look: if i < file.read { Look::Spent } else { Look::Plain },
                            from: if grows {
                                From::Place(format!("table-{i}"), stagger(i))
                            } else {
                                From::Nowhere
                            },
                        }
                    }
                }
            }
        }
    }
}

/// How long entry `i` of a group waits for the ones before it.
fn stagger(i: usize) -> u32 {
    u32::try_from(i).unwrap_or_default().saturating_mul(NEXT)
}

/// The label over the files, all their bytes counted up and down.
#[component]
fn OnDisk(change: Change) -> Element {
    let count = use_count(change);
    rsx! {
        "Files on disk, {byte_count(count)}"
    }
}

/// The size of the files a step has left.
fn on_disk(step: &Step) -> usize {
    step.files
        .iter()
        .filter(|file| !file.is_gone)
        .map(|file| file.bytes.len())
        .sum()
}

/// The place in its file of the entry `tile` was read from.
fn origin(step: &Step, tile: &Tile, wait: u32) -> From {
    let place = tile.file.and_then(|number| {
        let file = step.files.iter().find(|file| file.number == number)?;
        let i = file.tiles.iter().position(|other| other.key == tile.key)?;
        Some(format!("file-{number}-{i}"))
    });
    place.map_or(From::Nowhere, |place| From::File(place, wait))
}

/// The entry being dealt with and the ones behind it, in one row so one can slide to the other.
fn queue(step: &Step, last: Option<&Step>) -> Vec<Seat> {
    let from = |tile: &Tile, at: usize| match step.act {
        Act::Wait => From::Right(stagger(at)),
        Act::Flush => From::Right(AFTER_FLUSH.saturating_add(stagger(at))),
        Act::Fill => origin(step, tile, 400_u32.saturating_add(stagger(at))),
        Act::Refill | Act::Found => origin(step, tile, 0),
        Act::Write
        | Act::Pop
        | Act::Keep
        | Act::Stale
        | Act::Deleted
        | Act::Save
        | Act::Remove
        | Act::Ask
        | Act::RuledOut => From::Nowhere,
    };
    let current = step.current.iter().map(|tile| Seat {
        at: 0,
        tile: tile.clone(),
        look: match step.act {
            Act::Pop | Act::Refill => Look::Picked,
            Act::Stale | Act::Deleted => Look::Dropped,
            Act::Wait
            | Act::Write
            | Act::Flush
            | Act::Fill
            | Act::Keep
            | Act::Save
            | Act::Remove
            | Act::Ask
            | Act::RuledOut
            | Act::Found => Look::Plain,
        },
        from: from(tile, 0),
    });
    let waiting = step.waiting.iter().zip(1..).map(|(tile, at)| Seat {
        at,
        tile: tile.clone(),
        look: Look::Plain,
        from: from(tile, at),
    });
    // The answer to the read before this one makes way.
    let leaving = last
        .filter(|last| step.act == Act::Ask && last.act == Act::Found)
        .into_iter()
        .flat_map(|last| last.waiting.iter().zip(1..))
        .map(|(tile, at)| Seat {
            at,
            tile: tile.clone(),
            look: Look::Leaving,
            from: From::Nowhere,
        });
    current.chain(waiting).chain(leaving).collect()
}

/// What a step shows, and where the step is.
#[derive(Clone, Copy, Debug)]
struct View {
    visit: u32,
    index: usize,
    shown: Shown,
}

impl PartialEq for View {
    fn eq(&self, other: &Self) -> bool {
        (self.visit, self.index) == (other.visit, other.index)
    }
}

/// A label, and the way its arrow points if it has one.
type Label = (&'static str, Option<&'static str>);

/// The labels the entry being dealt with takes in turn.
const CURRENT: [Label; 3] = [
    ("Write", Some(ARROW_LEFT)),
    ("Smallest", Some(ARROW_LEFT)),
    ("Read", None),
];

/// The labels the ones behind it take in turn.
const WAITING: [Label; 3] = [
    ("Waiting", None),
    ("Heap, by key", Some(ARROW_UP)),
    ("Answer", Some(ARROW_UP)),
];

/// The index in [`CURRENT`] and [`WAITING`] of a step's labels.
fn labels(act: Act) -> usize {
    match act {
        Act::Wait | Act::Write | Act::Flush => 0,
        Act::Fill
        | Act::Pop
        | Act::Refill
        | Act::Keep
        | Act::Stale
        | Act::Deleted
        | Act::Save
        | Act::Remove => 1,
        Act::Ask | Act::RuledOut | Act::Found => 2,
    }
}

/// What the entries have come to at a step. Another visit to a scene fades in over this one, and
/// so does a step back.
#[component]
fn State(view: View) -> Element {
    // Every sentence takes its room in every scene, so the rows under it hold still.
    let files = SCENES.iter().flat_map(|scene| &scene.steps);
    let files = files.map(|step| step.says.clone());
    let crash = chickadee_crash::STEPS.iter().map(|step| step.says.clone());
    let says: BTreeSet<_> = files.chain(crash).collect();
    let says: Vec<_> = says.into_iter().collect();
    rsx! {
        div { class: "demo-state demo-store layers",
            for layer in use_layers(view, |old, new| old.visit == new.visit && old.index <= new.index) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    p { class: "demo-says demo-laid",
                        Laid { texts: says.clone(), now: layer.value.shown.says() }
                    }
                    match layer.value.shown {
                        Shown::Files { step, last } => rsx! {
                            Entries { visit: layer.value.visit, index: layer.value.index, step, last }
                        },
                        Shown::Crash { step, last } => rsx! {
                            Crash { step, last }
                        },
                    }
                }
            }
        }
    }
}

/// A label over the row of entries, laid over the others that come in its place.
#[component]
fn Labels(all: [Label; 3], now: usize) -> Element {
    rsx! {
        dt { class: "demo-laid",
            for (i, (text, path)) in all.into_iter().enumerate() {
                span {
                    key: "{i}",
                    class: (i != now).then_some("demo-unsaid"),
                    aria_hidden: (i != now).then_some("true"),
                    if let Some(path) = path {
                        Arrow { path }
                    }
                    "{text}"
                }
            }
        }
    }
}

/// The rows of a scene about files.
#[component]
fn Entries(visit: u32, index: usize, step: &'static Step, last: Option<&'static Step>) -> Element {
    let now = labels(step.act);
    let to = on_disk(step);
    let change = Change {
        from: last.map_or(to, on_disk),
        to,
        id: (visit, index, false),
    };
    let table = step.table.iter().enumerate().map(|(at, tile)| Seat {
        at,
        tile: tile.clone(),
        look: Look::Plain,
        from: From::Place("queue-0".to_string(), 0),
    });
    let is_new = |number: usize| {
        last.is_some_and(|last| last.files.iter().all(|file| file.number != number))
    };
    rsx! {
        dl {
            div { class: "demo-pair",
                Labels { all: CURRENT, now }
                Labels { all: WAITING, now }
                Seats { name: "queue", seats: queue(step, last) }
            }
            dt {
                Arrow { path: ARROW_DOWN }
                "Table in memory"
            }
            Seats { name: "table", seats: table.collect::<Vec<_>>() }
            dt {
                Arrow { path: ARROW_DOWN }
                OnDisk { change }
            }
            dd { class: "demo-disk",
                for file in step.files.clone() {
                    FileBlock {
                        key: "{file.number}",
                        is_on: step.on == Some(file.number),
                        is_ruled_out: step.act == Act::RuledOut && step.on == Some(file.number),
                        is_new: is_new(file.number),
                        file,
                    }
                }
            }
        }
    }
}

/// Chickadee taking six writes, getting over a crash, merging the files the writes end up in and
/// looking up a key, a line of its source at a time.
#[component]
pub(crate) fn ChickadeeDemo() -> Element {
    let state = use_callback(move |(now, visit): (Place<Chickadee>, u32)| {
        let Some(shown) = Scene::at(now.scene).and_then(|scene| scene.shown(now.step)) else {
            return rsx! {};
        };
        rsx! {
            State { view: View { visit, index: now.step, shown } }
        }
    });
    rsx! {
        Player::<Chickadee> { title: "Three files become one", state,
            p { class: "demo-note",
                "Chickadee's real code, running in your browser. It flushes at 4 MB and compacts every tenth flush; the demo does both early, with its files in memory."
            }
            div { class: "link-row",
                a {
                    class: "panel-action",
                    href: "https://github.com/scadoshi/chickadee/blob/432cb26173032690478aa6b548365158cfe2a9de/src/lib/log/sstable/compact.rs",
                    "compact.rs"
                    ExternalArrow {}
                }
                a {
                    class: "panel-action",
                    href: "https://github.com/scadoshi/chickadee/blob/432cb26173032690478aa6b548365158cfe2a9de/src/lib/log/mod.rs",
                    "log/mod.rs"
                    ExternalArrow {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Chickadee>();
    }

    #[test]
    fn the_crash_stands_between_the_writes_and_the_merge() {
        let names: Vec<_> = (0..)
            .map_while(Chickadee::scene)
            .map(|scene| scene.name)
            .collect();
        assert_eq!(names, ["Writes", "A crash", "The merge", "A read"]);
    }
}
