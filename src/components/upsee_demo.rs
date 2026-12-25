//! The Upsee page's demo: a stick figure doing pull-ups, the points the model reads on it, and what
//! Upsee's counter makes of them.

use std::fmt::Write;

use dioxus::prelude::*;

use crate::components::demo_motion;
use crate::components::demo_player::{Panel, Place, Player};
use crate::components::layers::{Fading, Laid};
use crate::upsee_demo::{
    self, BAR, Body, HEAD, Keypoint, LINES, Limbs, Phase, Point, Reading, THRESHOLDS, Upsee,
    Verdict,
};

/// How much of the hang the trace shows, in milliseconds.
const SPAN: f64 = 7000.0;
/// The hang at the trace's bottom edge.
const RANGE: f64 = 0.24;
/// Where the lines to an arm's numbers end, as a share of the frame from its side.
const EDGE: f64 = 0.235;
/// The same for the line to the head's numbers, from the top.
const TOP: f64 = 0.115;
/// How high the numbers of a wrist, an elbow and a shoulder stand.
const ROWS: [f64; 3] = [0.165, 0.315, 0.475];
/// How long a mark takes to come or go, in milliseconds.
const MARK: f64 = 200.0;

/// A share as SVG units or percent, both of which run to 100 here.
fn hundred(share: f64) -> String {
    format!("{:.3}", share * 100.0)
}

/// A number as it reads in the demo, which never shows a negative zero.
fn shown(value: f64) -> String {
    format!("{:.2}", value.max(0.0))
}

/// A path through each of `lines` in turn.
fn path(lines: &[&[Point]]) -> String {
    let mut path = String::new();
    for line in lines {
        for (i, point) in line.iter().enumerate() {
            let command = if i == 0 { 'M' } else { 'L' };
            // Writing to a string can't fail.
            let _ = write!(path, "{command}{} {}", hundred(point.x), hundred(point.y));
        }
    }
    path
}

/// How much the ignored frames take the color out of what is read, from 0 to 1.
fn muted(time: f64) -> f64 {
    let (first, last) = upsee_demo::ignored();
    upsee_demo::part(time, first, MARK) * (1.0 - upsee_demo::part(time, last, MARK))
}

/// How green the count is, from 0 to 1. It turns as a rep counts and back a moment later.
fn lit(time: f64) -> f64 {
    let counted = upsee_demo::frames(time - 2000.0, time)
        .iter()
        .filter(|frame| frame.verdict == Verdict::Counted);
    counted
        .map(|frame| {
            let back = upsee_demo::part(time, frame.time + 1500.0, 500.0);
            upsee_demo::part(time, frame.time, MARK) * (1.0 - back)
        })
        .fold(0.0, f64::max)
}

/// The stick figure on its bar.
#[component]
fn Figure(time: f64) -> Element {
    let Body {
        head,
        neck,
        pelvis,
        limbs: [right, left],
    } = Body::at(time);
    let chin = Point {
        x: head.x,
        y: head.y + HEAD,
    };
    let arm = |side: Limbs| [side.grip, side.wrist, side.elbow, side.shoulder];
    let leg = |side: Limbs| [side.ankle, side.knee, side.hip];
    let across = |mut from: Vec<Point>, to: &[Point]| {
        from.extend(to.iter().rev());
        from
    };
    let arms = across(arm(right).to_vec(), &arm(left));
    let legs = across(leg(right).to_vec(), &leg(left));
    let blur = upsee_demo::blur(time);
    let style = if blur > 0.002 {
        format!(
            "filter: blur({:.3}cqw); opacity: {:.3}",
            blur * 1.7,
            blur.mul_add(-0.35, 1.0)
        )
    } else {
        String::new()
    };
    let height = hundred(BAR);
    rsx! {
        svg { class: "upsee-body", style, view_box: "0 0 100 100",
            path { class: "upsee-bar", d: "M27 {height}H73" }
            path { d: path(&[&arms, &[chin, neck, pelvis], &legs]) }
            circle { cx: hundred(head.x), cy: hundred(head.y), r: hundred(HEAD) }
        }
    }
}

/// A point the model reads: its dot, and a line to its numbers.
#[component]
fn Dot(at: Keypoint, to: Point, is_counted: bool) -> Element {
    rsx! {
        line {
            x1: hundred(at.x),
            y1: hundred(at.y),
            x2: hundred(to.x),
            y2: hundred(to.y),
        }
        circle {
            class: if is_counted { "upsee-key" },
            cx: hundred(at.x),
            cy: hundred(at.y),
            r: if is_counted { "1.55" } else { "1.1" },
        }
    }
}

/// A point's name over where it is.
#[component]
fn Numbers(name: &'static str, at: Keypoint, side: &'static str, top: f64) -> Element {
    let is_counted = matches!(name, "shoulder" | "wrist");
    rsx! {
        div {
            class: "upsee-tag upsee-{side}",
            class: if is_counted { "upsee-key" },
            style: "top: {hundred(top)}%",
            "{name}"
            b { "{shown(at.x)} {shown(at.y)}" }
        }
    }
}

/// What the model reads at `time`: every point, its line and its numbers.
#[component]
fn Points(time: f64) -> Element {
    let Reading { head, arms } = Reading::at(time);
    let crown = Point { x: 0.5, y: TOP };
    // The line starts at the head's edge, and is gone while the numbers are right above it.
    let hair = Keypoint {
        y: (head.y - HEAD - 0.01).max(TOP),
        ..head
    };
    let [wrist, elbow, shoulder] = ROWS;
    let sides = arms
        .into_iter()
        .zip([("right", EDGE), ("left", 1.0 - EDGE)]);
    let points: Vec<_> = sides
        .flat_map(|(arm, (side, edge))| {
            [
                ("elbow", arm.elbow, elbow),
                ("wrist", arm.wrist, wrist),
                ("shoulder", arm.shoulder, shoulder),
            ]
            .map(|(name, at, row)| (name, at, side, Point { x: edge, y: row }))
        })
        .collect();
    rsx! {
        svg { class: "upsee-points", view_box: "0 0 100 100",
            line {
                x1: hundred(hair.x),
                y1: hundred(hair.y),
                x2: hundred(crown.x),
                y2: hundred(crown.y),
            }
            circle { cx: hundred(head.x), cy: hundred(head.y), r: "1.1" }
            for &(name, at, side, to) in &points {
                Dot {
                    key: "{name}-{side}",
                    at,
                    to,
                    is_counted: name != "elbow",
                }
            }
        }
        Numbers { name: "head", at: head, side: "head", top: 0.0 }
        for (name, at, side, to) in points {
            Numbers {
                key: "{name}-{side}",
                name,
                at,
                side,
                top: to.y,
            }
        }
    }
}

/// The hang over the last seconds up to `time`: the frames that were read, the ones that were
/// ignored, and where a rep counted.
#[component]
fn Trace(time: f64) -> Element {
    let start = (time - SPAN).max(0.0);
    let place = |at: f64, hang: f64| Point {
        x: 1.0 - (time - at) / SPAN,
        y: hang / RANGE,
    };
    let hang = |at: f64| Reading::at(at).pose().hang();
    let is_ignored =
        |at: f64| upsee_demo::frame(at).is_some_and(|frame| frame.verdict == Verdict::Ignored);
    let now = place(time, hang(time));

    // A line of no length: its round ends make a dot, which the plot's own stretch leaves round.
    let dot = |x: f64, y: f64| format!("M{} {}h0.001", hundred(x), hundred(y));

    // Runs of frames of a kind, each starting where the one before it ended.
    let mut runs = vec![(is_ignored(start), vec![place(start, hang(start))])];
    let taken = upsee_demo::frames(start, time);
    let points = taken.iter().map(|frame| {
        let point = place(frame.time, frame.hang);
        (frame.verdict == Verdict::Ignored, point)
    });
    for (ignored, point) in points.chain([(is_ignored(time), now)]) {
        let Some((kind, run)) = runs.last_mut() else {
            break;
        };
        if *kind == ignored {
            run.push(point);
        } else if let Some(&joint) = run.last() {
            runs.push((ignored, vec![joint, point]));
        }
    }
    let drawn = |ignored: bool| {
        let runs = runs.iter().filter(|(kind, _)| *kind == ignored);
        let runs: Vec<&[Point]> = runs.map(|(_, run)| run.as_slice()).collect();
        path(&runs)
    };
    let counted = taken
        .iter()
        .filter(|frame| frame.verdict == Verdict::Counted)
        .map(|frame| {
            let Point { x, y } = place(frame.time, frame.hang);
            let grown = upsee_demo::part(time, frame.time, MARK);
            let left = upsee_demo::part(x, 0.0, 0.02);
            let style = format!("stroke-width: {:.2}; opacity: {left:.3}", grown * 12.0);
            (dot(x, y), style)
        });
    rsx! {
        svg { view_box: "0 0 100 100", preserve_aspect_ratio: "none",
            path { d: drawn(false) }
            path { class: "upsee-ignored", d: drawn(true) }
            for (i, (d, style)) in counted.enumerate() {
                path { key: "{i}", class: "upsee-hit", d, style }
            }
            path { class: "upsee-now", d: dot(now.x, now.y) }
        }
    }
}

/// The figure, what is read on it and the code behind that, at a place.
#[component]
fn Stage(place: Place<Upsee>, visit: u32) -> Element {
    let Some(step) = Upsee::step(place.scene, place.step) else {
        return rsx! {};
    };
    let pictures = demo_motion::use_gentle_timeline(step.stretch, visit);
    // The words, the code and the counter go by the picture on its way in.
    let time = pictures
        .last()
        .map_or_else(|| step.stretch.to.into(), |last| last.value.time * 1000.0);
    let pose = Reading::at(time).pose();
    let (reps, phase, is_ignored) = upsee_demo::frame(time)
        .map_or((0, Phase::Down, false), |frame| {
            (frame.reps, frame.phase, frame.verdict == Verdict::Ignored)
        });
    let mute = format!("--mute: {:.1}%", muted(time) * 100.0);

    rsx! {
        Panel { code: step.code, line: step.line(time), lines: LINES, tall: None }
        div { class: "demo-state upsee", style: "{mute}",
            p { class: "demo-says demo-laid",
                Laid { texts: Upsee::words(), now: step.words }
            }
            div { class: "upsee-see",
                div {
                    p { class: "upsee-label", "Points the model reads: x, y" }
                    div {
                        class: "upsee-view",
                        role: "img",
                        aria_label: "A stick figure doing pull-ups, with a dot on its head, shoulders, elbows and wrists",
                        div { class: "demo-pictures", aria_hidden: "true",
                            for layer in pictures.clone() {
                                div {
                                    key: "{layer.id}",
                                    class: layer.class(),
                                    style: layer.value.style(),
                                    Figure { time: layer.value.time * 1000.0 }
                                    Points { time: layer.value.time * 1000.0 }
                                }
                            }
                        }
                    }
                }
                div { class: "upsee-reads",
                    div {
                        p { class: "upsee-label", "Reps" }
                        p {
                            class: "upsee-number upsee-count",
                            style: "--lit: {lit(time) * 100.0:.1}%",
                            Fading { text: reps.to_string() }
                        }
                        p { class: "upsee-label",
                            Fading { text: "phase: {phase:?}" }
                        }
                    }
                    div {
                        p { class: "upsee-label", "Hang" }
                        p { class: "upsee-number", "{shown(pose.hang())}" }
                        p { class: "upsee-label", "below the wrists" }
                    }
                    div {
                        p { class: "upsee-label", "Confidence" }
                        p { class: "upsee-number upsee-sure", "{shown(pose.confidence())}" }
                        p { class: "upsee-label",
                            Fading {
                                text: if is_ignored { "ignored".to_string() } else { format!("floor {:.2}", THRESHOLDS.min_confidence) },
                            }
                        }
                    }
                }
            }
            div { class: "upsee-past",
                p { class: "upsee-label", "Hang over time" }
                div { class: "upsee-trace", aria_hidden: "true",
                    div { class: "upsee-plot",
                        for limit in [THRESHOLDS.up, THRESHOLDS.down] {
                            span {
                                key: "{limit}",
                                class: "upsee-limit",
                                style: "top: {hundred(limit / RANGE)}%",
                                "{limit:.2}"
                            }
                        }
                        div { class: "demo-pictures",
                            for layer in pictures {
                                div {
                                    key: "{layer.id}",
                                    class: layer.class(),
                                    style: layer.value.style(),
                                    Trace { time: layer.value.time * 1000.0 }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// How Upsee counts: a rep, a wobble that doesn't count and a blurred picture it ignores.
#[component]
pub(crate) fn UpseeDemo() -> Element {
    let state = use_callback(move |(place, visit): (Place<Upsee>, u32)| {
        rsx! {
            Stage { place, visit }
        }
    });
    rsx! {
        Player::<Upsee> { title: "What counts as a rep", state,
            p { class: "demo-note",
                "The figure and its numbers are made up. The rule that counts them is Upsee's."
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
        demo_player::tests::assert_back_undoes_forward::<Upsee>();
    }

    #[test]
    fn a_path_moves_to_each_line_s_start() {
        let point = |x, y| Point { x, y };
        let lines: [&[Point]; 2] = [&[point(0.1, 0.2), point(0.3, 0.4)], &[point(0.5, 0.0)]];
        assert_eq!(path(&lines), "M10.000 20.000L30.000 40.000M50.000 0.000");
    }

    #[test]
    fn the_count_is_green_right_after_a_rep_and_the_points_are_gray_while_ignored() {
        assert!(lit(3000.0) < f64::EPSILON);
        assert!(lit(4900.0) > 0.99);
        assert!(lit(7500.0) < f64::EPSILON);
        assert!(muted(10_000.0) < f64::EPSILON);
        assert!(muted(20_000.0) > 0.99);
        assert!(muted(23_000.0) < f64::EPSILON);
    }
}
