//! The demo on the Rustmas and Sharpmas pages: a made-up day solved in both languages, the check
//! before an answer is sent, and the contract in each language side by side.

use dioxus::prelude::*;

use crate::advent_demo::{self, Advent, Lead, Step};
use crate::components::advent_picture::{self, Mark};
use crate::components::demo_motion::{self, Moment};
use crate::components::demo_player::{self, Panel, Place, Player};
use crate::components::layers::use_layers;
use crate::demo::Excerpt;

/// The box's width until it is measured, in pixels.
const WIDTH: f64 = 1352.0;
/// Under this the two languages stand one over the other. The container query in main.css says the
/// same.
const NARROW: f64 = 736.0;
/// A line of code, and the padding over and under a panel's lines.
const LINE: f64 = 21.0;
const PADDING: f64 = 32.0;
/// A file's name and the space under it.
const FILE: f64 = 26.0;

/// Where the panels stand: `top` and `height` for the first, `second` for the top of the other
/// where they are stacked.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    top: f64,
    height: f64,
    second: f64,
}

impl Layout {
    /// Under the picture at first, then over the whole box. Either way they end where it does.
    fn at(turned: f64, is_narrow: bool) -> Self {
        let mix = |from: f64, to: f64| (to - from).mul_add(turned, from);
        let lines = |count: f64| count.mul_add(LINE, PADDING);
        let (top, height) = if is_narrow {
            (mix(287.0, 52.0), mix(lines(9.0), lines(8.0)))
        } else {
            (mix(257.0, 68.0), mix(lines(9.0), lines(18.0)))
        };
        Self {
            top,
            height,
            second: top + FILE + height + 30.0,
        }
    }
}

/// One mark of the picture.
#[component]
fn Drawn(mark: Mark) -> Element {
    match mark {
        Mark::Box {
            x,
            y,
            width,
            height,
            squash,
            tone,
            shown,
        } => {
            let tall = height * squash;
            rsx! {
                rect {
                    class: "advent-box {tone.class()}",
                    x: "{x - width / 2.0:.1}",
                    y: "{y - tall / 2.0:.1}",
                    width: "{width:.1}",
                    height: "{tall:.1}",
                    rx: "{height * 0.311:.1}",
                    opacity: "{shown:.3}",
                }
            }
        }
        Mark::Bar {
            x,
            y,
            width,
            height,
            shown,
        } => rsx! {
            rect {
                class: "advent-bar",
                x: "{x - width / 2.0:.1}",
                y: "{y - height / 2.0:.1}",
                width: "{width:.1}",
                height: "{height}",
                rx: "{height / 2.0}",
                opacity: "{shown:.3}",
            }
        },
        Mark::Text {
            x,
            y,
            words,
            size,
            tone,
            ground,
            anchor,
            shown,
        } => rsx! {
            text {
                class: "{size.class()} {tone.class()}",
                class: if let Some(ground) = ground { "{ground.class()}" },
                style: if let Some(ground) = ground { "--ink: {100.0 * ground.ink():.1}%" },
                x: "{x:.1}",
                y: "{y + 5.0:.1}",
                text_anchor: anchor.name(),
                opacity: "{shown:.3}",
                "{words}"
            }
        },
        Mark::Star {
            x,
            y,
            radius,
            pop,
            lit,
        } => {
            // A five-pointed star of radius 1, its inner corners halfway in.
            const STAR: &str = "M0 -1L.294 -.405L.951 -.309L.476 .155L.588 .809L0 .5L-.588 .809L-.476 .155L-.951 -.309L-.294 -.405Z";
            rsx! {
                g { transform: "translate({x:.1} {y:.1}) scale({radius:.3})",
                    path { class: "advent-star", d: STAR }
                    path {
                        class: "advent-star advent-lit",
                        d: STAR,
                        transform: "scale({pop:.3})",
                        opacity: "{lit:.3}",
                    }
                }
            }
        }
        Mark::Dot { x, y, shown } => rsx! {
            circle {
                class: "advent-dot",
                cx: "{x:.1}",
                cy: "{y:.1}",
                r: "3",
                opacity: "{shown:.3}",
            }
        },
    }
}

/// The band where it goes on over the gap between the panels. Like theirs, it slides within a
/// function and fades from one to the next.
#[component]
fn Bridge(code: &'static Excerpt, line: usize, #[props(!optional)] tall: Option<usize>) -> Element {
    let bands = use_layers((code, line, tall), |old, new| old.0 == new.0);
    rsx! {
        for layer in bands {
            div {
                key: "{layer.id}",
                class: "advent-bridge {layer.class()}",
                class: if layer.value.2 == Some(layer.value.1) { "demo-tall" },
                aria_hidden: "true",
                style: "--line: {demo_player::row(layer.value.1, layer.value.2)}",
            }
        }
    }
}

/// The picture and both languages' code at a step, `lead`'s first.
#[component]
fn Stage(step: &'static Step, visit: u32, lead: Lead) -> Element {
    // Two steps can share a line, so the stretch tells them apart.
    let (turn, pictures) = demo_motion::use_moment(step.stretch, visit, Moment::from);
    let mut measured = use_signal(|| None::<f64>);
    let width = measured().unwrap_or(WIDTH);
    let is_narrow = width < NARROW;
    let gap = if is_narrow { 16.0 } else { 28.0 };
    let (rust, csharp) = (&step.pair.rust, &step.pair.csharp);
    let (names, first, second) = match lead {
        Lead::Rust => (["Rust", "C#"], rust, csharp),
        Lead::CSharp => (["C#", "Rust"], csharp, rust),
    };
    // Every picture turns with the page, so what they share holds its place as one fades.
    let marks = |time| {
        let now = Moment { time, turn };
        advent_picture::marks(now, width, gap, is_narrow, names)
    };
    let layout = Layout::at(turn, is_narrow);
    let line = step.line();
    // Side by side, a line that breaks in one language is as tall in the other, so the rows still
    // meet.
    let own = [first, second].map(advent_demo::tall_line);
    let tall = if is_narrow {
        own
    } else {
        [own[0].or(own[1]); 2]
    };
    let lines = first.code.lines().count();
    rsx! {
        div {
            class: "advent",
            class: if measured().is_none() { "advent-unmeasured" },
            class: if turn > 0.0 { "advent-turned" },
            style: "--top: {layout.top:.1}px; --height: {layout.height:.1}px; --second: {layout.second:.1}px; --turned: {turn:.3}",
            onresize: move |event| {
                if let Ok(size) = event.get_content_box_size() {
                    measured.set(Some(size.width));
                }
            },
            div {
                class: "demo-pictures",
                role: "img",
                "aria-label": "One puzzle solved in Rust and C#, then checked",
                for layer in pictures {
                    svg {
                        key: "{layer.id}",
                        class: "advent-picture {layer.class()}",
                        style: layer.value.style(),
                        for (i, mark) in marks(layer.value.time).into_iter().enumerate() {
                            Drawn { key: "{i}", mark }
                        }
                    }
                }
            }
            div { class: "advent-code",
                Panel { code: first, line, lines, tall: tall[0] }
            }
            if let Some(line) = line {
                Bridge { code: first, line, tall: tall[0] }
            }
            div { class: "advent-code advent-second",
                Panel { code: second, line, lines, tall: tall[1] }
            }
        }
    }
}

/// One made-up day in Rust and C#. Both projects' pages have it, each with its own language as
/// the `lead`.
#[component]
pub(crate) fn AdventDemo(lead: Lead) -> Element {
    let state = use_callback(move |(now, visit): (Place<Advent>, u32)| {
        let Some(step) = Advent::step(now.scene, now.step) else {
            return rsx! {};
        };
        rsx! {
            Stage { step, visit, lead }
        }
    });
    rsx! {
        Player::<Advent> { title: "One day, solved twice", state,
            p { class: "demo-note",
                "A sample puzzle with made-up input and answers. Time is not to scale."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Advent>();
    }

    /// The last panel's foot, which `.advent` in main.css is as tall as.
    #[test]
    fn the_code_ends_at_the_same_place_in_every_scene() {
        let foot = |top: f64, layout: Layout| top + FILE + layout.height;
        let [before, after] = [0.0, 1.0].map(|turned| Layout::at(turned, false));
        assert_eq!(foot(before.top, before), 504.0);
        assert_eq!(foot(after.top, after), 504.0);
        let [before, after] = [0.0, 1.0].map(|turned| Layout::at(turned, true));
        assert_eq!(foot(before.top, before), 534.0);
        assert_eq!(foot(after.second, after), 534.0);
    }
}
