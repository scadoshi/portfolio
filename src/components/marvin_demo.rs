//! The Marvin page's demo: a chat in the terminal, the trip a line takes beside it, and the history
//! Marvin holds.

use dioxus::prelude::*;
use orangui::icons::{ARROW_RIGHT, DockIcon};

use crate::components::demo_motion::{self, Picture};
use crate::components::demo_player::{Panel, Place, Player};
use crate::components::layers::{Laid, Layer};
use crate::marvin_demo::{
    self, COMMAND, FULL, History, Kind, LHS, LINES, Line, Marvin, RHS, SLOTS, SUMMARY, Speaker,
    Trip,
};

/// How long a letter or a word takes to come in, in milliseconds.
const FADE: f64 = 160.0;
/// How long a line of the terminal takes to open its room, in milliseconds.
const OPEN: f64 = 240.0;

/// What `draw` makes of the time in each of `layers`, one over the other.
fn pictures(layers: &[Layer<Picture>], draw: fn(f64) -> Element) -> Element {
    rsx! {
        div { class: "demo-pictures",
            for layer in layers {
                div {
                    key: "{layer.id}",
                    class: layer.class(),
                    aria_hidden: layer.hidden(),
                    style: layer.value.style(),
                    {draw(layer.value.time * 1000.0)}
                }
            }
        }
    }
}

/// How much of a line's piece shows at `time`, from 0 to 1.
fn strength(line: &Line, index: usize, time: f64) -> f64 {
    ((time - f64::from(line.arrives(index))) / FADE).clamp(0.0, 1.0)
}

/// A line of the terminal at `time`. Letters still to come keep their room, so a word never changes
/// rows halfway.
fn terminal_line(line: &Line, time: f64) -> Element {
    let class = match line.kind {
        Kind::Rule => "marvin-line marvin-rule",
        Kind::Typed => "marvin-line marvin-typed",
        Kind::Said => "marvin-line",
    };
    let open = marvin_demo::ease_out((time - f64::from(line.at)) / OPEN);
    let mut there = String::new();
    let mut coming = Vec::new();
    let mut later = String::new();
    for (i, piece) in line.pieces.iter().enumerate() {
        let strength = strength(line, i, time);
        if strength >= 1.0 {
            there.push_str(piece);
        } else if strength > 0.0 {
            coming.push((i, piece.clone(), strength));
        } else {
            later.push_str(piece);
        }
    }
    rsx! {
        div { class, style: "grid-template-rows: {open:.3}fr",
            p {
                "{there}"
                for (i, piece, strength) in coming {
                    span { key: "{i}", style: "opacity: {strength:.2}", "{piece}" }
                }
                if !later.is_empty() {
                    span { class: "marvin-later", "{later}" }
                }
            }
        }
    }
}

/// The terminal at `time`, its newest line in view.
fn terminal(time: f64) -> Element {
    rsx! {
        div { class: "marvin-window",
            div { class: "marvin-lines",
                for line in marvin_demo::printed(time) {
                    Fragment { key: "{line.at}", {terminal_line(line, time)} }
                }
            }
        }
    }
}

/// The style of a box's words, which slide in from its left.
fn sliding(part: f64) -> String {
    format!(
        "opacity: {part:.3}; transform: translateX({:.2}px)",
        10.0 * (part - 1.0)
    )
}

/// What goes in, an arrow, and what comes out.
#[component]
fn Pair(trip: Trip, labels: [&'static str; 2], given: Vec<String>, came: String) -> Element {
    let [from, to] = labels;
    rsx! {
        div { class: "marvin-trip", style: "opacity: {trip.shown:.3}",
            p { class: "marvin-label", "{from}" }
            p { class: "marvin-label marvin-out", "{to}" }
            div { class: "marvin-box",
                div { style: sliding(trip.first),
                    for text in given {
                        p { key: "{text}", "{text}" }
                    }
                }
            }
            div {
                class: "marvin-arrow",
                style: "opacity: {0.65f64.mul_add(trip.second, 0.35):.3}",
                DockIcon { path: ARROW_RIGHT }
            }
            div { class: "marvin-box",
                p { style: sliding(trip.second), "{came}" }
            }
        }
    }
}

/// The trip a line takes, at `time`: to the tool and back, to a command's name, or into the summary.
fn trips(time: f64) -> Element {
    let [question, command, compact] = [0, 1, 2].map(|scene| Trip::at(scene, time));
    rsx! {
        if question.shown > 0.0 {
            Pair {
                trip: question,
                labels: ["Claude asks", "Rust answers"],
                given: vec!["multiply".to_string(), format!("lhs {LHS}"), format!("rhs {RHS}")],
                came: marvin_demo::product(LHS, RHS),
            }
        }
        if command.shown > 0.0 {
            Pair {
                trip: command,
                labels: ["You type", "Marvin reads"],
                given: vec![COMMAND.to_string()],
                came: marvin_demo::command(COMMAND),
            }
        }
        if compact.shown > 0.0 {
            div { class: "marvin-trip", style: "opacity: {compact.shown:.3}",
                p { class: "marvin-label marvin-wide", "The summary" }
                div { class: "marvin-box marvin-wide",
                    p { style: sliding(compact.first), "{SUMMARY}" }
                }
            }
        }
    }
}

/// How many messages there are at `time`.
fn message_count(time: f64) -> Element {
    let count = History::at(time).messages(time);
    let noun = if count == 1 { "message" } else { "messages" };
    rsx! {
        p { class: "marvin-label", "{count} {noun}" }
    }
}

/// The messages Marvin holds at `time`, yours on the right and Claude's across.
fn messages(time: f64) -> Element {
    let history = History::at(time);
    let slots = (0..SLOTS).filter_map(|index| Some((index, history.slot(index, time)?)));
    rsx! {
        div { class: "marvin-slots",
            for (i, slot) in slots {
                div {
                    key: "{i}",
                    class: match slot.from {
                        Speaker::You => "marvin-message marvin-yours",
                        Speaker::Claude => "marvin-message",
                    },
                    style: "opacity: {slot.shown:.3}; transform: translateY({5.0 * (1.0 - slot.shown):.2}px)",
                }
            }
        }
    }
}

/// How much of the history goes along with the next message, at `time`.
fn meter(time: f64) -> Element {
    let tokens = History::at(time).tokens(time);
    let share = f64::from(tokens) / f64::from(*FULL);
    rsx! {
        div { class: "marvin-share", style: "transform: scaleX({share:.4})" }
        p { "{marvin_demo::formatted(tokens)} tokens of history" }
    }
}

/// The terminal, the trip, the history and the code behind them, at a place.
#[component]
fn Stage(place: Place<Marvin>, visit: u32) -> Element {
    let Some(step) = Marvin::step(place.scene, place.step) else {
        return rsx! {};
    };
    let layers = demo_motion::use_timeline(step.stretch, visit);
    let time = layers
        .last()
        .map_or_else(|| step.stretch.to.into(), |last| last.value.time * 1000.0);

    rsx! {
        Panel { code: step.code, line: step.line(time), lines: LINES, tall: None }
        div { class: "demo-state marvin",
            p { class: "demo-says demo-laid",
                Laid { texts: Marvin::words(), now: step.words }
            }
            div {
                p { class: "marvin-label", "Terminal" }
                div { class: "marvin-terminal", {pictures(&layers, terminal)} }
            }
            div { class: "marvin-trips", {pictures(&layers, trips)} }
            div {
                div { class: "marvin-head",
                    p { class: "marvin-label", "Chat history" }
                    div { class: "marvin-count", {pictures(&layers, message_count)} }
                }
                div { class: "marvin-history",
                    div { class: "marvin-slots", aria_hidden: "true",
                        for i in 0..SLOTS {
                            div { key: "{i}", class: "marvin-slot" }
                        }
                    }
                    {pictures(&layers, messages)}
                }
            }
            div {
                p { class: "marvin-label", "Sent with the next message" }
                div { class: "marvin-meter", {pictures(&layers, meter)} }
            }
        }
    }
}

/// How Marvin chats: a question that takes a tool, a command, and a long chat made short.
#[component]
pub(crate) fn MarvinDemo() -> Element {
    let state = use_callback(move |(place, visit): (Place<Marvin>, u32)| {
        rsx! {
            Stage { place, visit }
        }
    });
    rsx! {
        Player::<Marvin> { title: "A chat in the terminal", state,
            p { class: "demo-note", "A recording of a made-up chat, not a live model." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Marvin>();
    }

    #[test]
    fn a_line_comes_in_piece_by_piece_and_ends_whole() {
        let line = marvin_demo::printed(5000.0).nth(2).unwrap();
        assert_eq!(line.kind, Kind::Typed);
        let start = f64::from(line.at);
        assert!(strength(line, 0, start) < f64::EPSILON);
        assert!(strength(line, 0, start + FADE) > 0.99);
        assert!(strength(line, 9, start + FADE) < f64::EPSILON);
        assert!(strength(line, line.pieces.len() - 1, 3700.0) > 0.99);
    }
}
