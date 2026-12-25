//! The Chickadee demo's read: the key it wants, over the bloom filter of each file it asks.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use orangui::icons::{ARROW_DOWN, ARROW_UP};

use crate::chickadee_demo::{Act, Bit, Step, Stored, Tile};
use crate::components::chickadee_demo::{From, Look, Seat, Seats};
use crate::components::demo_motion::{Arrow, use_moves};
use crate::components::layers::Coded;

/// The place of the answer in the row, under its label.
const ANSWER: usize = 2;
/// How long the bits and the verdict take before the answer leaves its file, in milliseconds.
const JUDGED: u32 = 1000;

/// How many of the bits on show the key picks. It can pick one twice, which counts once.
fn picked(filter: &[Bit]) -> usize {
    filter.iter().filter(|bit| bit.is_picked).count()
}

/// How many of the bits the key picks are off.
fn off(filter: &[Bit]) -> usize {
    let is_off = |bit: &&Bit| bit.is_picked && !bit.is_on;
    filter.iter().filter(is_off).count()
}

/// `count` bits, in words.
fn bits(count: usize) -> String {
    match count {
        1 => "1 bit".to_string(),
        count => format!("{count} bits"),
    }
}

/// What the bits say about `key`.
fn verdict(filter: &[Bit], key: &str) -> String {
    match off(filter) {
        0 => format!("All {} are on, so it is worth a look", picked(filter)),
        1 => format!("1 bit is off, so `{key}` was never here"),
        off => format!("{off} bits are off, so `{key}` was never here"),
    }
}

/// The label over the filters: the order they are asked in, then what the key picks in `file`.
fn label(act: Act, file: Option<&Stored>) -> String {
    match file {
        Some(file) if act != Act::Ask => {
            format!("{} picked by the key", bits(picked(&file.filter)))
        }
        _ => "Filters, newest file first".to_string(),
    }
}

/// The key a read wants, its answer, and the answer to the read before it on its way out.
fn seats(step: &Step, last: Option<&Step>) -> Vec<Seat> {
    let seat = |at, look, from| {
        move |tile: &Tile| Seat {
            at,
            tile: tile.clone(),
            look,
            from,
        }
    };
    let from = step.on.map_or(From::Nowhere, |on| {
        From::File(format!("filter-{on}"), JUDGED)
    });
    let leaving = last
        .filter(|last| step.act == Act::Ask && last.act == Act::Found)
        .and_then(|last| last.waiting.first());
    let key = step.current.as_ref();
    key.map(seat(0, Look::Plain, From::Nowhere))
        .into_iter()
        .chain(step.waiting.first().map(seat(ANSWER, Look::Plain, from)))
        .chain(leaving.map(seat(ANSWER, Look::Leaving, From::Nowhere)))
        .collect()
}

/// A file's filter: a tile for each bit, and what the ones the key picks come to once it is asked.
#[component]
fn Filter(
    file: Stored,
    key_wanted: String,
    row: usize,
    rows: usize,
    is_on: bool,
    is_judged: bool,
    is_new: bool,
) -> Element {
    let moves = use_moves();
    let appears = moves && use_hook(|| is_new);
    let has_off = off(&file.filter) > 0;
    let size = file.filter.len();
    let set = file.filter.iter().filter(|bit| bit.is_on).count();
    let mut nth = 0_usize;
    let tiles = file.filter.iter().map(|bit| {
        let at = nth;
        nth = nth.saturating_add(usize::from(bit.is_picked));
        (*bit, at)
    });
    rsx! {
        div {
            class: "demo-asked",
            class: if appears { "demo-appear" },
            class: if file.is_gone { "demo-leaving" },
            class: if moves && is_judged { "demo-judged" },
            class: if is_judged && has_off { "demo-refuses" },
            style: "grid-row: {row} / span {rows}",
            aria_hidden: file.is_gone.then_some("true"),
            div { class: "demo-filter", class: if is_on { "demo-block-on" },
                span { class: "demo-lifts", "data-place": "filter-{file.number}" }
                p { "File {file.number}, {size} bit filter" }
                div {
                    class: "demo-bits",
                    role: "img",
                    aria_label: "{bits(size)}, {set} on",
                    for (i, (bit, nth)) in tiles.enumerate() {
                        span {
                            key: "{i}",
                            class: "demo-bit",
                            class: if bit.is_on { "demo-bit-on" },
                            class: if file.is_asked && bit.is_picked { "demo-bit-picked" },
                            style: "--demo-nth: {nth}",
                        }
                    }
                }
                p {
                    class: "demo-verdict",
                    class: if has_off { "demo-error" } else { "demo-ok" },
                    if file.is_asked {
                        span { Coded { text: verdict(&file.filter, &key_wanted) } }
                    }
                }
            }
        }
    }
}

/// The key, its answer and the filters at a step.
#[component]
pub(super) fn Read(step: &'static Step, last: Option<&'static Step>) -> Element {
    let on = |number: usize| step.on == Some(number);
    let asked = step.files.iter().find(|file| on(file.number));
    let now = label(step.act, asked);
    let labels: BTreeSet<String> = [Act::Ask, Act::Found]
        .into_iter()
        .flat_map(|act| step.files.iter().map(move |file| label(act, Some(file))))
        .collect();
    let is_new = |number: usize| {
        last.is_some_and(|last| last.files.iter().all(|file| file.number != number))
    };
    // The newest file is at the top. Files that are gone keep their rows while they fade, so the
    // ones still here count from the top again.
    let row = |file: &Stored| {
        let newer = step
            .files
            .iter()
            .filter(|other| other.is_gone == file.is_gone && other.number > file.number);
        newer.count().saturating_add(1)
    };
    // The merged file's card is taller than the ones it replaces. It lies over all of their rows,
    // so none of them grows while they fade.
    let gone = step.files.iter().filter(|file| file.is_gone).count();
    let rows = |file: &Stored| if file.is_gone { 1 } else { gone.max(1) };
    let key = step.current.as_ref().map_or("", |tile| &tile.key);
    rsx! {
        dl { class: "demo-lookup",
            div { class: "demo-pair",
                dt { "Looking for" }
                dt {
                    Arrow { path: ARROW_UP }
                    "Answer"
                }
                Seats { name: "queue", seats: seats(step, last) }
            }
            dt { class: "demo-laid",
                for text in labels {
                    span {
                        key: "{text}",
                        class: (text != now).then_some("demo-unsaid"),
                        aria_hidden: (text != now).then_some("true"),
                        Arrow { path: ARROW_DOWN }
                        "{text}"
                    }
                }
            }
            dd { class: "demo-filters",
                for file in step.files.iter().rev() {
                    Filter {
                        key: "{file.number}",
                        key_wanted: key,
                        row: row(file),
                        rows: rows(file),
                        is_on: on(file.number),
                        is_judged: step.act != Act::Ask && on(file.number),
                        is_new: is_new(file.number),
                        file: file.clone(),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chickadee_demo::SCENES;

    const ON: Bit = Bit {
        is_on: true,
        is_picked: true,
    };
    const OFF: Bit = Bit {
        is_on: false,
        is_picked: true,
    };
    const OTHER: Bit = Bit {
        is_on: true,
        is_picked: false,
    };

    /// Every number in the words can be counted on the page.
    #[test]
    fn the_words_count_the_bits_on_show() {
        assert_eq!(
            verdict(&[ON, OTHER, ON], "k"),
            "All 2 are on, so it is worth a look"
        );
        assert_eq!(
            verdict(&[ON, OFF, OTHER], "k"),
            "1 bit is off, so `k` was never here"
        );
        assert_eq!(
            verdict(&[OFF, OFF, ON], "k"),
            "2 bits are off, so `k` was never here"
        );
        let said: Vec<_> = SCENES[2]
            .steps
            .iter()
            .filter(|step| step.act != Act::Ask)
            .map(|step| {
                let file = step.files.iter().find(|file| step.on == Some(file.number));
                let filter = &file.unwrap().filter;
                (label(step.act, file), verdict(filter, "and"))
            })
            .collect();
        let said: Vec<_> = said.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let label = "7 bits picked by the key";
        assert_eq!(
            said,
            [
                (label, "5 bits are off, so `and` was never here"),
                (label, "3 bits are off, so `and` was never here"),
                (label, "All 7 are on, so it is worth a look"),
                (label, "All 7 are on, so it is worth a look"),
            ]
        );
    }

    #[test]
    fn the_answer_leaves_before_the_next_read() {
        let steps = &SCENES[2].steps;
        let looks = |i: usize| -> Vec<Look> {
            let last = i.checked_sub(1).map(|i| &steps[i]);
            seats(&steps[i], last)
                .iter()
                .map(|seat| seat.look)
                .collect()
        };
        assert_eq!(looks(0), [Look::Plain]);
        assert_eq!(looks(3), [Look::Plain, Look::Plain]);
        assert_eq!(looks(4), [Look::Plain, Look::Leaving]);
        assert_eq!(looks(5), [Look::Plain, Look::Plain]);
    }
}
