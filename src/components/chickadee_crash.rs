//! The Chickadee demo's crash: the log on disk, a row for each record, over the table in memory.

use dioxus::prelude::*;
use orangui::icons::ARROW_DOWN;

use crate::chickadee_crash::{Act, Record, Step, Verdict};
use crate::chickadee_demo::Tile;
use crate::components::chickadee_demo::{Entry, From, Look, Seat, Seats};
use crate::components::demo_motion::{Arrow, use_moves};

/// How many bytes of a record are its header.
const HEADER: usize = 10;
/// How long a record takes to be written, in milliseconds. `.demo-writes` in main.css says the
/// same.
const WRITTEN: u32 = 560;
/// How long a record that passes shows it before its entry leaves, in milliseconds.
const PASSED: u32 = 320;

/// How long a step's motions take and how long it stands still after, in milliseconds.
pub(super) fn times(act: Act) -> (u32, u32) {
    match act {
        Act::Log => (600, 1400),
        Act::Apply => (1200, 1300),
        Act::Crash => (700, 2300),
        Act::Reopen => (300, 1700),
        Act::Check => (400, 1500),
        Act::Restore => (1000, 1400),
        Act::Skip => (700, 2400),
    }
}

/// What there is to see of a record's entry. The power goes out before the first letter of a cut
/// one is written, so only its command is there.
fn entry(record: &Record) -> Tile {
    let mut tile = record.entry.clone();
    if record.bytes.len() < record.size {
        tile.text.clear();
    }
    tile
}

/// The entries in the table. One that joins it comes from its record in the log, and the crash
/// takes them all.
fn table(step: &Step, last: Option<&Step>) -> Vec<Seat> {
    let verdict = |step: &Step, on: usize| step.log.get(on).map(|record| record.verdict);
    let wait = |on: usize| match last.and_then(|last| verdict(last, on)) {
        None => WRITTEN,
        Some(Verdict::Unread) if verdict(step, on) == Some(Verdict::Passed) => PASSED,
        Some(_) => 0,
    };
    let from = step.on.map_or(From::Nowhere, |on| {
        From::File(format!("log-{on}"), wait(on))
    });
    let held = step.table.iter().map(|tile| (tile, Look::Plain));
    let taken = last
        .filter(|_| step.act == Act::Crash)
        .into_iter()
        .flat_map(|last| &last.table)
        .map(|tile| (tile, Look::Leaving));
    held.chain(taken)
        .enumerate()
        .map(|(at, (tile, look))| Seat {
            at,
            tile: tile.clone(),
            look,
            from: from.clone(),
        })
        .collect()
}

/// A record: its header in three tiles, its entry, and a stretch with nothing in it for the
/// bytes that never made it. A new one is written from its start.
#[component]
fn Row(at: usize, record: Record, is_new: bool) -> Element {
    let writes = use_moves() && use_hook(|| is_new);
    let made = record.bytes.len().saturating_sub(HEADER);
    let lost = record.size.saturating_sub(record.bytes.len());
    let verdict = match record.verdict {
        Verdict::Unread => "",
        Verdict::Passed => "demo-ok",
        Verdict::Failed => "demo-error",
    };
    let has_failed = record.verdict == Verdict::Failed;
    let tile = entry(&record);
    rsx! {
        div {
            class: "demo-record",
            class: if writes { "demo-writes" },
            class: if has_failed { "demo-refuses" },
            style: "--demo-made: {made}fr; --demo-lost: {lost}fr",
            span { class: "demo-field {verdict}", "{record.magic}" }
            span { class: "demo-field {verdict}", "{record.checksum}" }
            span { class: "demo-field {verdict}", "{record.length}" }
            div { class: "demo-written", "data-place": "log-{at}",
                Entry {
                    tile,
                    look: if has_failed { Look::Struck } else { Look::Plain },
                    from: From::Nowhere,
                }
            }
            if lost > 0 {
                span {
                    class: "demo-lost",
                    role: "img",
                    aria_label: "{lost} bytes never made it",
                }
            }
        }
    }
}

/// The log and the table at a step.
#[component]
pub(super) fn Crash(step: &'static Step, last: Option<&'static Step>) -> Element {
    // An entry lifts off its record twice, into the table and back into it after the crash. A
    // record read again is a new element, so the second time starts afresh.
    let is_read_again = matches!(
        step.act,
        Act::Reopen | Act::Check | Act::Restore | Act::Skip
    );
    rsx! {
        dl { class: "demo-crash",
            dt {
                Arrow { path: ARROW_DOWN }
                "Log on disk"
            }
            dd { class: "demo-log",
                for (at, record) in step.log.iter().cloned().enumerate() {
                    Row {
                        key: "{at}-{is_read_again}",
                        at,
                        record,
                        is_new: last.is_none_or(|last| last.log.len() <= at),
                    }
                }
            }
            dt {
                Arrow { path: ARROW_DOWN }
                "Table in memory"
            }
            Seats { name: "table", seats: table(step, last) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chickadee_crash::STEPS;

    #[test]
    fn a_cut_record_shows_its_command_because_no_letter_was_written() {
        for record in STEPS.iter().flat_map(|step| &step.log) {
            let shown = entry(record);
            assert_eq!(shown.command, record.entry.command);
            if record.bytes.len() < record.size {
                assert_eq!(shown.text, "");
                let made = &record.bytes[HEADER..];
                assert!(made.len() >= 4, "the command is the first four bytes");
                assert!(!made.iter().any(u8::is_ascii_alphabetic), "{made:?}");
            } else {
                assert_eq!(shown.text, record.entry.text);
            }
        }
    }

    #[test]
    fn the_crash_empties_the_table_and_the_replay_fills_it_from_the_log() {
        let steps: Vec<_> = STEPS.iter().collect();
        for (i, step) in steps.iter().enumerate() {
            let last = i.checked_sub(1).map(|i| steps[i]);
            let seats = table(step, last);
            if step.act == Act::Crash {
                assert_eq!(seats.len(), 2);
                assert!(seats.iter().all(|seat| seat.look == Look::Leaving));
            } else {
                assert_eq!(seats.len(), step.table.len());
            }
        }
    }
}
