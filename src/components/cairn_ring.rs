//! Cairn's progress ring in its default shape, a squircle: a faint track with the share filled
//! over it from twelve o'clock, clockwise, and an end that rides the line as the fill grows. The
//! geometry is Cairn's own (`progress_rings.rs`), for one ring.

use std::f64::consts::TAU;
use std::fmt::Write as _;

use dioxus::prelude::*;

/// Width of the drawing's coordinate box; the CSS sets its size on screen.
const BOX: f64 = 100.0;
/// The ring's width, in box units.
const STROKE: f64 = 10.5;
/// How much of a ring short of its goal stays open, in box units.
const GAP: f64 = 3.0;
/// The shortest dash, on a 100-long ring: one press of many still draws both ends.
const SLIVER: f64 = 0.5;
/// Degree of the ring's superellipse.
const RING_DEGREE: i32 = 5;
/// Degree of the superellipse the fill ends in, and of the mark beside a figure.
const END_DEGREE: i32 = 4;
/// Points on a closed line.
const STEPS: u32 = 184;
/// How many of a line's points each piece of its [`curve`] spans.
const STRIDE: u8 = 8;
/// Points on each half of an end's curve.
const END_STEPS: u32 = 12;
/// How far an end runs back under the dash it closes, in box units, so no seam shows.
const END_LAP: f64 = 1.0;

/// The points of a superellipse of half-width `r` about (`c`, `c`), clockwise from twelve o'clock.
/// They sit half as far apart in the corners, where the line turns.
fn superellipse(c: f64, r: f64, degree: i32) -> Vec<(f64, f64)> {
    (0..STEPS)
        .map(|i| {
            let even = TAU * f64::from(i) / f64::from(STEPS);
            let (sin, cos) = (even + (4.0 * even).sin() / 8.0).sin_cos();
            let sum = sin.abs().powi(degree) + cos.abs().powi(degree);
            let reach = r / sum.powf(f64::from(degree).recip());
            (c + reach * sin, c - reach * cos)
        })
        .collect()
}

/// The closed path through `points` as smooth curves, one for each [`STRIDE`] of them.
fn curve(points: &[(f64, f64)]) -> String {
    let stride = usize::from(STRIDE);
    // A curve's handle is a third of the way its points run at that end, and the points either
    // side of it are two steps apart.
    let reach = f64::from(STRIDE) / 6.0;
    let around = || points.iter().cycle();
    let mut knots = around()
        .skip(points.len().saturating_sub(1))
        .zip(around())
        .zip(around().skip(1))
        .step_by(stride)
        .take(points.len().div_ceil(stride).saturating_add(1))
        .map(|((before, at), after)| {
            let handle = ((after.0 - before.0) * reach, (after.1 - before.1) * reach);
            (*at, handle)
        });
    let Some(((x, y), (dx, dy))) = knots.next() else {
        return String::new();
    };
    let mut d = format!("M{x:.2} {y:.2}C{:.2} {:.2}", x + dx, y + dy);
    for (i, ((x, y), (dx, dy))) in knots.enumerate() {
        // `S` mirrors the handle before it, so only the first is written out.
        let command = if i == 0 { ' ' } else { 'S' };
        // Writing into a `String` cannot fail.
        let _ = write!(d, "{command}{:.2} {:.2} {x:.2} {y:.2}", x - dx, y - dy);
    }
    d.push('Z');
    d
}

/// How far it is round the closed line through `points`.
fn perimeter(points: &[(f64, f64)]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum()
}

/// The end of a fill, pointing right from the end of its dash at the origin.
fn end() -> String {
    let half = STROKE / 2.0;
    let bend = |part: f64| part.abs().powf(2.0 / f64::from(END_DEGREE)).copysign(part) * half;
    let mut d = format!("M{:.2} {:.2}", -END_LAP, -half);
    for i in 0..=2 * END_STEPS {
        let turn = f64::from(i) / f64::from(END_STEPS) - 1.0;
        let (sin, cos) = (turn * TAU / 4.0).sin_cos();
        // Writing into a `String` cannot fail.
        let _ = write!(d, "L{:.2} {:.2}", bend(cos.max(0.0)), bend(sin));
    }
    let _ = write!(d, "L{:.2} {half:.2}Z", -END_LAP);
    d
}

/// The dash, on a 100-long ring, that fills `fraction` of a ring `length` long.
///
/// The two ends add a stroke's width, so the dash is that much short of the share. A ring short of
/// its goal also stays [`GAP`] open, and a full one is dashed all the way round.
fn dash(fraction: f64, length: f64) -> f64 {
    if fraction >= 1.0 {
        return 100.0;
    }
    if fraction <= 0.0 {
        return 0.0;
    }
    let percent = 100.0 / length;
    let drawn = (fraction * 100.0).min(100.0 - GAP * percent);
    (drawn - STROKE * percent).max(SLIVER)
}

/// The ring's line and its ends, the same at any count.
#[derive(Clone, Debug, PartialEq)]
struct Outline {
    /// The ring's path.
    line: String,
    /// How long it is, in box units.
    length: f64,
    /// Where it starts, from the top.
    top: f64,
    /// The end's path.
    end: String,
}

impl Outline {
    fn new() -> Self {
        let points = superellipse(BOX / 2.0, (BOX - STROKE) / 2.0, RING_DEGREE);
        Self {
            line: curve(&points),
            length: perimeter(&points),
            top: STROKE / 2.0,
            end: end(),
        }
    }
}

/// The ring at `count` of `goal`. It eases to a new count and turns to the success color once the
/// goal is met.
#[component]
pub(crate) fn Ring(count: u32, goal: u32) -> Element {
    let ring = use_hook(Outline::new);
    let class = if count >= goal {
        "cairn-fill cairn-met"
    } else if count == 0 {
        "cairn-fill cairn-empty"
    } else {
        "cairn-fill"
    };
    let filled = dash(f64::from(count) / f64::from(goal), ring.length);
    rsx! {
        svg { class: "cairn-ring", view_box: "0 0 {BOX} {BOX}", "aria-hidden": "true",
            path { class: "cairn-track", d: "{ring.line}", stroke_width: "{STROKE}" }
            path {
                class: "{class}",
                d: "{ring.line}",
                stroke_width: "{STROKE}",
                "pathLength": "100",
                style: "stroke-dashoffset: {100.0 - filled:.2}",
            }
            // SVG has only flat and round line ends, so each end is a shape of its own: one fixed
            // at twelve o'clock, one that rides the line with the dash.
            path {
                class: "{class} cairn-end",
                d: "{ring.end}",
                transform: "translate({BOX / 2.0} {ring.top:.2}) scale(-1 1)",
            }
            path {
                class: "{class} cairn-end",
                d: "{ring.end}",
                style: "offset-path: path('{ring.line}'); offset-distance: {filled:.2}%",
            }
        }
    }
}

/// The small mark in the ring's color and shape before the figure's label.
#[component]
pub(crate) fn RingKey(met: bool) -> Element {
    let line = use_hook(|| curve(&superellipse(1.0, 1.0, END_DEGREE)));
    rsx! {
        svg {
            class: if met { "cairn-key cairn-met" } else { "cairn-key" },
            view_box: "0 0 2 2",
            "aria-hidden": "true",
            path { d: "{line}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_press_fills_more_and_only_the_goal_closes_the_ring() {
        let length = Outline::new().length;
        let fills: Vec<f64> = (0..=8)
            .map(|count| dash(f64::from(count) / 8.0, length))
            .collect();
        assert!(fills.is_sorted_by(|a, b| a < b), "{fills:?}");
        assert!(fills[0].abs() < f64::EPSILON);
        assert!((fills[8] - 100.0).abs() < f64::EPSILON);
        let open = (100.0 - fills[7]) * length / 100.0;
        assert!(open > STROKE + GAP, "only {open} left open at 7 of 8");
    }

    #[test]
    fn the_ring_stays_inside_its_box() {
        let points = superellipse(BOX / 2.0, (BOX - STROKE) / 2.0, RING_DEGREE);
        let reach = points
            .iter()
            .flat_map(|(x, y)| [x, y])
            .map(|at| (at - BOX / 2.0).abs())
            .fold(0.0, f64::max);
        assert!((reach + STROKE / 2.0 - BOX / 2.0).abs() < 1e-9, "{reach}");
    }
}
