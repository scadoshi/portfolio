//! Cairn's progress rings: one inside the other, today innermost, each a faint track with its share
//! filled over it from twelve o'clock, clockwise. The rings are squircles, circles or squares, and
//! morph from one to the next, the ends of their fills with them. The geometry is Cairn's own
//! (`progress_rings.rs`), and so is the morph (`ring_preview.rs`).

use std::f64::consts::TAU;
use std::fmt::Write as _;

use dioxus::core::Task;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::demo_motion;

/// Width of the drawing's coordinate box; the CSS sets its size on screen.
const BOX: f64 = 100.0;
/// A ring's width, in box units.
const STROKE: f64 = 10.5;
/// Between two rings, and how much of a ring short of its goal stays open, in box units.
const GAP: f64 = 3.0;
/// Each ring's radius, or half its width, outermost first.
const RADII: [f64; 3] = [
    (BOX - STROKE) / 2.0,
    (BOX - STROKE) / 2.0 - (STROKE + GAP),
    INNERMOST,
];
/// The innermost ring's radius.
const INNERMOST: f64 = (BOX - STROKE) / 2.0 - 2.0 * (STROKE + GAP);
/// The shortest dash, on a 100-long ring: one press of many still draws both ends.
const SLIVER: f64 = 0.5;
/// Degree of the superellipse the innermost squircle ring is drawn on. The others are its
/// parallels.
const RING_DEGREE: i32 = 5;
/// Degree of the superellipse a squircle ring's fill ends in.
const END_DEGREE: f64 = 4.0;
/// Degree of the superellipse of the mark beside a figure.
const KEY_DEGREE: i32 = 4;
/// Points on a ring's line. A multiple of eight puts one on each corner of a square.
const STEPS: u32 = 184;
/// How many of a line's points each piece of its [`curve`] spans.
const STRIDE: u8 = 8;
/// Points on each half of an end's curve.
const END_STEPS: u32 = 12;
/// How far an end runs back under the dash it closes, in box units, so no seam shows.
const END_LAP: f64 = 1.0;
/// How far neighboring lines of a square's fill overlap, in box units, so no seam shows.
const OVERLAP: f64 = 0.5;
/// How long a frame of a morph shows, in milliseconds.
const FRAME: u32 = 16;
/// How many frames a morph takes: 350 milliseconds of them.
const FRAMES: u32 = 22;

/// A point, in box units.
type Point = (f64, f64);

/// The outline the rings are drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RingShape {
    /// The site's corner curve, carried all the way round.
    Squircle,
    /// Plain circles.
    Circle,
    /// Squares with sharp corners.
    Square,
}

impl RingShape {
    /// Every shape, in the order Cairn's Settings shows them.
    pub(crate) const ALL: [Self; 3] = [Self::Squircle, Self::Circle, Self::Square];

    /// Its name in Cairn's Settings.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Squircle => "Squircle",
            Self::Circle => "Circle",
            Self::Square => "Square",
        }
    }
}

/// The stretch of time a ring counts over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Period {
    /// Today.
    Day,
    /// This month.
    Month,
    /// This year.
    Year,
}

impl Period {
    /// The label over the period's figure.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Day => "today",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// What a period has logged, and what it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ring {
    /// The period counted.
    pub period: Period,
    /// Logged in it so far.
    pub count: u32,
    /// The goal's share of it, at least 1.
    pub goal: u32,
}

impl Ring {
    /// The share filled, 0 to 1.
    fn fraction(self) -> f64 {
        (f64::from(self.count) / f64::from(self.goal)).min(1.0)
    }

    /// The class of the ring's color: its period's own, or the success color once its goal is met.
    fn color(self) -> &'static str {
        if self.count >= self.goal {
            return "cairn-met";
        }
        match self.period {
            Period::Day => "cairn-day",
            Period::Month => "cairn-month",
            Period::Year => "cairn-year",
        }
    }
}

/// The shape of a fill's two ends: half a superellipse, as wide as the ring.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ends {
    /// Degree of the superellipse: two is round, more is squarer.
    degree: f64,
    /// How far it runs past the dash, as a share of half the ring's width.
    depth: f64,
}

impl Ends {
    const SQUIRCLE: Self = Self {
        degree: END_DEGREE,
        depth: 1.0,
    };
    const ROUND: Self = Self {
        degree: 2.0,
        depth: 1.0,
    };
    const FLAT: Self = Self {
        degree: END_DEGREE,
        depth: 0.0,
    };

    /// The end's outline, pointing right from the end of its dash at the origin.
    fn outline(self) -> Vec<Point> {
        let half = STROKE / 2.0;
        let bend = |part: f64| part.abs().powf(2.0 / self.degree).copysign(part) * half;
        let around = (0..=2 * END_STEPS).map(|i| {
            let turn = f64::from(i) / f64::from(END_STEPS) - 1.0;
            let (sin, cos) = (turn * TAU / 4.0).sin_cos();
            (bend(cos.max(0.0)) * self.depth, bend(sin))
        });
        std::iter::once((-END_LAP, -half))
            .chain(around)
            .chain([(-END_LAP, half)])
            .collect()
    }
}

/// The point of a superellipse of half-width `r` about the middle of the box, seen at `angle`
/// clockwise from twelve o'clock, then moved out along its normal by `grow`. Lines that differ
/// only in `grow` are the same distance apart all the way round.
fn superellipse_at(angle: f64, r: f64, degree: i32, grow: f64) -> Point {
    let (sin, cos) = angle.sin_cos();
    let sum = sin.abs().powi(degree) + cos.abs().powi(degree);
    let reach = r / sum.powf(f64::from(degree).recip());
    let across = sin.abs().powi(degree.saturating_sub(1)).copysign(sin);
    let up = cos.abs().powi(degree.saturating_sub(1)).copysign(cos);
    let length = across.hypot(up);
    (
        BOX / 2.0 + reach * sin + grow * across / length,
        BOX / 2.0 - reach * cos - grow * up / length,
    )
}

/// The points of a ring of `shape` and radius `radius`, clockwise from twelve o'clock. Every shape
/// has as many, so one blends into another point by point.
fn line(shape: RingShape, radius: f64) -> Vec<Point> {
    (0..STEPS)
        .map(|i| {
            let angle = TAU * f64::from(i) / f64::from(STEPS);
            match shape {
                // Half as far apart in the corners, where the line turns.
                RingShape::Squircle => superellipse_at(
                    angle + (4.0 * angle).sin() / 8.0,
                    INNERMOST,
                    RING_DEGREE,
                    radius - INNERMOST,
                ),
                // A superellipse of degree two is a circle.
                RingShape::Circle => superellipse_at(angle, radius, 2, 0.0),
                RingShape::Square => {
                    let (sin, cos) = angle.sin_cos();
                    let reach = radius / sin.abs().max(cos.abs());
                    (BOX / 2.0 + reach * sin, BOX / 2.0 - reach * cos)
                }
            }
        })
        .collect()
}

/// The open path through `points`.
fn open_path(points: &[Point]) -> String {
    let mut d = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        // Writing into a `String` cannot fail.
        let _ = write!(d, "{command}{x:.2} {y:.2}");
    }
    d
}

/// The closed path through `points`.
fn closed_path(points: &[Point]) -> String {
    let mut d = open_path(points);
    d.push('Z');
    d
}

/// The closed path through `points` as smooth curves, one for each [`STRIDE`] of them. Only for
/// points that run smoothly, with no corner.
fn curve(points: &[Point]) -> String {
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

/// How far it is along the open line through `points`.
fn span(points: &[Point]) -> f64 {
    points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum()
}

/// How far it is round the closed line through `points`.
fn perimeter(points: &[Point]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum()
}

/// The dash, on a 100-long ring, that fills `fraction` of a ring `length` long.
///
/// The two ends add `ends` to it, so the dash is that much short of the share. A ring short of its
/// goal also stays [`GAP`] open, and a full one is dashed all the way round.
fn dash(fraction: f64, ends: f64, length: f64) -> f64 {
    if fraction >= 1.0 {
        return 100.0;
    }
    if fraction <= 0.0 {
        return 0.0;
    }
    let percent = 100.0 / length;
    let drawn = (fraction * 100.0).min(100.0 - GAP * percent);
    (drawn - ends * percent).max(SLIVER)
}

/// One of the lines a square's fill is drawn with.
#[derive(Clone, Debug, PartialEq)]
struct Side {
    /// The line it follows.
    line: [Point; 2],
    /// How long the line counts as, on a 100-long ring.
    length: f64,
    /// How much of its 100-long dash is shifted out of sight.
    offset: f64,
}

/// The lines that fill `fraction` of a square ring of half-width `r`, flat at both ends wherever
/// it stops.
///
/// Each side is a line of its own, and the first to reach a corner fills it: one line round the
/// corner would leave a notch in an end that stops just past it. All are dashed by the ring's whole
/// length, so the fill eases from one to the next.
fn sides(r: f64, fraction: f64) -> Vec<Side> {
    let (half, middle) = (STROKE / 2.0, BOX / 2.0);
    let percent = 100.0 / (8.0 * r);
    let dashed = if fraction >= 1.0 {
        100.0 + OVERLAP * percent
    } else {
        dash(fraction, 0.0, 8.0 * r)
    };
    let (near, far) = (middle - r, middle + r);
    let early = half - OVERLAP;
    [
        [(middle, near), (far + half, near)],
        [(far, near + early), (far, far + half)],
        [(far - early, far), (near - half, far)],
        [(near, far - early), (near, near - half)],
        [(near + early, near), (middle + OVERLAP, near)],
    ]
    .into_iter()
    .zip([0.0, 1.0, 3.0, 5.0, 7.0])
    .map(|(line, before)| {
        // Each line after the first starts just short of the corner's end.
        let start = if before > 0.0 {
            before * r + early
        } else {
            0.0
        };
        Side {
            line,
            length: span(&line) * percent,
            // Below nothing, the dash would start late.
            offset: (100.0 - dashed + start * percent).max(0.0),
        }
    })
    .collect()
}

/// The rings' lines, outermost first, and the ends of their fills: a shape's, or a moment between
/// two.
#[derive(Clone, Debug, PartialEq)]
struct Outlines {
    /// Each ring's points.
    lines: Vec<Vec<Point>>,
    /// The ends of every fill.
    ends: Ends,
}

impl Outlines {
    fn new(shape: RingShape) -> Self {
        Self {
            lines: RADII.map(|radius| line(shape, radius)).to_vec(),
            ends: match shape {
                RingShape::Squircle => Ends::SQUIRCLE,
                RingShape::Circle => Ends::ROUND,
                RingShape::Square => Ends::FLAT,
            },
        }
    }

    /// The outlines `share` of the way from these to `to`.
    fn blend(&self, to: &Self, share: f64) -> Self {
        let between = |a: f64, b: f64| a + (b - a) * share;
        let lines = self.lines.iter().zip(&to.lines).map(|(from, to)| {
            from.iter()
                .zip(to)
                .map(|(a, b)| (between(a.0, b.0), between(a.1, b.1)))
                .collect()
        });
        Self {
            lines: lines.collect(),
            ends: Ends {
                degree: between(self.ends.degree, to.ends.degree),
                depth: between(self.ends.depth, to.ends.depth),
            },
        }
    }
}

/// The rings to draw in `shape`, and whether they are on their way to it. A new shape morphs from
/// whatever is drawn, or jumps under reduced motion.
fn use_outlines(shape: RingShape) -> (Outlines, bool) {
    let mut shown = use_signal(|| Outlines::new(shape));
    let mut morphing = use_signal(|| false);
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|shape| {
        if let Some(task) = running.take() {
            task.cancel();
        }
        let from = shown.peek().clone();
        let to = Outlines::new(shape);
        if from == to {
            morphing.set(false);
            return;
        }
        running.set(Some(spawn(async move {
            morphing.set(true);
            if !demo_motion::is_reduced() {
                for frame in 1..FRAMES {
                    let left = 1.0 - f64::from(frame) / f64::from(FRAMES);
                    shown.set(from.blend(&to, 1.0 - left.powi(3)));
                    TimeoutFuture::new(FRAME).await;
                }
            }
            shown.set(to);
            // The last frame has to be on screen before the fills ease again, or they would ease
            // the rest of the way to it.
            TimeoutFuture::new(FRAME.saturating_mul(2)).await;
            morphing.set(false);
        })));
    }));
    (shown(), morphing())
}

/// One ring drawn through `points`: its track and its fill.
///
/// SVG has only flat and round line ends, so any other is a shape of its own over a flat dash: one
/// fixed at twelve o'clock, and one that rides the line with the dash.
#[component]
fn RingLine(points: Vec<Point>, ends: Ends, ring: Ring) -> Element {
    let top = points.first().map_or(0.0, |top| top.1);
    let d = if ends == Ends::SQUIRCLE {
        curve(&points)
    } else {
        closed_path(&points)
    };
    let color = ring.color();
    let class = if ring.count == 0 {
        format!("cairn-fill {color} cairn-empty")
    } else {
        format!("cairn-fill {color}")
    };
    let track = rsx! {
        path { class: "cairn-track {color}", d: "{d}", stroke_width: "{STROKE}" }
    };
    if ends == Ends::FLAT {
        return rsx! {
            {track}
            for (i, side) in sides(BOX / 2.0 - top, ring.fraction()).into_iter().enumerate() {
                path {
                    key: "{i}",
                    class: "{class}",
                    d: open_path(&side.line),
                    stroke_width: "{STROKE}",
                    "pathLength": "{side.length:.3}",
                    style: "stroke-dashoffset: {side.offset:.2}",
                }
            }
        };
    }
    let is_round = ends == Ends::ROUND;
    let filled = dash(ring.fraction(), ends.depth * STROKE, perimeter(&points));
    let end = closed_path(&ends.outline());
    rsx! {
        {track}
        path {
            class: "{class}",
            class: if is_round { "cairn-round" },
            d: "{d}",
            stroke_width: "{STROKE}",
            "pathLength": "100",
            style: "stroke-dashoffset: {100.0 - filled:.2}",
        }
        if !is_round {
            path {
                class: "{class} cairn-end",
                d: "{end}",
                transform: "translate({BOX / 2.0} {top:.2}) scale(-1 1)",
            }
            path {
                class: "{class} cairn-end",
                d: "{end}",
                style: "offset-path: path('{d}'); offset-distance: {filled:.2}%",
            }
        }
    }
}

/// The rings, innermost first in `rings`. They ease to a new count, turn to the success color once
/// their goal is met, and morph to a new `shape`.
#[component]
pub(crate) fn Rings(rings: [Ring; 3], shape: RingShape) -> Element {
    let (Outlines { lines, ends }, morphing) = use_outlines(shape);
    rsx! {
        svg {
            class: "cairn-rings",
            class: if morphing { "cairn-morphing" },
            view_box: "0 0 {BOX} {BOX}",
            "aria-hidden": "true",
            for (points, ring) in lines.into_iter().zip(rings.into_iter().rev()) {
                RingLine { key: "{ring.period.label()}", points, ends, ring }
            }
        }
    }
}

/// The small mark in the ring's color and shape before its figure's label.
#[component]
pub(crate) fn RingKey(ring: Ring, shape: RingShape) -> Element {
    rsx! {
        svg {
            class: "cairn-key {ring.color()}",
            view_box: "0 0 {BOX} {BOX}",
            "aria-hidden": "true",
            match shape {
                RingShape::Squircle => {
                    let points: Vec<Point> = (0..STEPS)
                        .map(|i| TAU * f64::from(i) / f64::from(STEPS))
                        .map(|angle| superellipse_at(angle, BOX / 2.0, KEY_DEGREE, 0.0))
                        .collect();
                    rsx! { path { d: closed_path(&points) } }
                }
                RingShape::Circle => rsx! { circle { cx: "50%", cy: "50%", r: "50%" } },
                RingShape::Square => rsx! { rect { width: "100%", height: "100%" } },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_press_fills_more_and_only_the_goal_closes_the_ring() {
        for shape in [RingShape::Squircle, RingShape::Circle] {
            let length = perimeter(&line(shape, INNERMOST));
            let fills: Vec<f64> = (0..=8)
                .map(|count| dash(f64::from(count) / 8.0, STROKE, length))
                .collect();
            assert!(fills.is_sorted_by(|a, b| a < b), "{shape:?}: {fills:?}");
            assert!(fills[0].abs() < f64::EPSILON);
            assert!((fills[8] - 100.0).abs() < f64::EPSILON);
            let open = (100.0 - fills[7]) * length / 100.0;
            assert!(open > STROKE + GAP, "{shape:?}: only {open} open at 7 of 8");
        }
    }

    #[test]
    fn a_square_fills_its_share_from_side_to_side() {
        for r in RADII {
            for count in 1..=8 {
                let share = f64::from(count) / 8.0;
                let drawn: Vec<f64> = sides(r, share)
                    .iter()
                    .map(|side| {
                        let on = (100.0 - side.offset).clamp(0.0, side.length) / side.length;
                        span(&side.line) * on
                    })
                    .filter(|drawn| *drawn > 0.0)
                    .collect();
                let laps =
                    f64::from(u32::try_from(drawn.len()).unwrap().saturating_sub(1)) * OVERLAP;
                let want = if count == 8 {
                    8.0 * r + OVERLAP
                } else {
                    share * 8.0 * r
                };
                let got = drawn.iter().sum::<f64>() - laps;
                assert!((got - want).abs() < 1e-9, "{count} of 8 at {r}: {got}");
            }
        }
    }

    #[test]
    fn every_shape_stays_inside_the_box_with_a_gap_between_its_rings() {
        for shape in RingShape::ALL {
            let [outer, middle, inner] = RADII.map(|radius| line(shape, radius));
            let reach = outer
                .iter()
                .flat_map(|(x, y)| [x, y])
                .map(|at| (at - BOX / 2.0).abs())
                .fold(0.0, f64::max);
            assert!((reach + STROKE / 2.0 - BOX / 2.0).abs() < 1e-9, "{shape:?}");
            for (outer, inner) in [(&outer, &middle), (&middle, &inner)] {
                for a in inner {
                    let between = outer
                        .iter()
                        .map(|b| (b.0 - a.0).hypot(b.1 - a.1))
                        .fold(f64::MAX, f64::min);
                    // The nearest point can sit a little along the line from the nearest spot.
                    let gap = between - STROKE;
                    assert!((GAP - 1e-9..GAP + 0.2).contains(&gap), "{shape:?}: {gap}");
                }
            }
        }
    }

    #[test]
    fn a_morph_starts_on_one_shape_and_ends_on_the_next() {
        let [squircle, circle, square] = RingShape::ALL.map(Outlines::new);
        for (from, to) in [
            (&squircle, &circle),
            (&circle, &square),
            (&square, &squircle),
        ] {
            assert_eq!(&from.blend(to, 0.0), from);
            let end = from.blend(to, 1.0);
            for (a, b) in end.lines.iter().flatten().zip(to.lines.iter().flatten()) {
                assert!((a.0 - b.0).hypot(a.1 - b.1) < 1e-9);
            }
        }
    }
}
