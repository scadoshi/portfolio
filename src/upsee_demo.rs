//! The scenes of the Upsee page's demo: a stick figure's pull-ups, a wobble and a blurred picture,
//! beside the lines of Upsee that read them. The figure is a function of time, and the rule that
//! counts its reps runs here as it does in Upsee.

use std::sync::LazyLock;

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// What Upsee keeps of the model's answer.
static KEYPOINTS: Excerpt = Excerpt {
    file: "movenet.rs",
    lang: "rust",
    code: "let keypoint = |index| -> anyhow::Result<Keypoint> {
    Ok(Keypoint {
        y: read(index, 0)?,
        confidence: read(index, 2)?,
    })
};
Ok(Pose {
    left_shoulder: keypoint(LEFT_SHOULDER)?,
    right_shoulder: keypoint(RIGHT_SHOULDER)?,
    left_wrist: keypoint(LEFT_WRIST)?,
    right_wrist: keypoint(RIGHT_WRIST)?,
})",
};

/// The one number a pose comes down to.
static HANG: Excerpt = Excerpt {
    file: "domain.rs",
    lang: "rust",
    code: "pub(crate) fn hang(&self) -> f32 {
    f32::midpoint(self.left_shoulder.y, self.right_shoulder.y)
        - f32::midpoint(self.left_wrist.y, self.right_wrist.y)
}",
};

/// The rule.
static OBSERVE: Excerpt = Excerpt {
    file: "domain.rs",
    lang: "rust",
    code: "pub(crate) fn observe(&mut self, pose: &Pose) -> Option<u32> {
    if pose.confidence() < self.thresholds.min_confidence {
        return None;
    }
    let hang = pose.hang();
    match self.phase {
        Phase::Down if hang < self.thresholds.up => {
            self.phase = Phase::Up;
            self.reps = self.reps.saturating_add(1);
            Some(self.reps)
        }
        Phase::Up if hang > self.thresholds.down => {
            self.phase = Phase::Down;
            None
        }
        _ => None,
    }
}",
};

/// The lines of the longest excerpt, which the code's box is sized to.
pub(crate) const LINES: usize = 18;

/// A point the model reports: where it is in the square frame, from 0 at the top left to 1, and
/// how sure the model is of it. Upsee keeps no `x`; the drawing needs one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Keypoint {
    pub x: f64,
    pub y: f64,
    pub confidence: f64,
}

/// The four points Upsee judges a pull-up on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pose {
    left_shoulder: Keypoint,
    right_shoulder: Keypoint,
    left_wrist: Keypoint,
    right_wrist: Keypoint,
}

impl Pose {
    /// The mean confidence of the four.
    pub(crate) fn confidence(&self) -> f64 {
        (self.left_shoulder.confidence
            + self.right_shoulder.confidence
            + self.left_wrist.confidence
            + self.right_wrist.confidence)
            / 4.0
    }

    /// How far the shoulders are below the wrists, as a share of the frame.
    pub(crate) fn hang(&self) -> f64 {
        f64::midpoint(self.left_shoulder.y, self.right_shoulder.y)
            - f64::midpoint(self.left_wrist.y, self.right_wrist.y)
    }
}

/// Where Upsee draws its lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thresholds {
    /// A hang below this is the top of a rep.
    pub up: f64,
    /// A hang above this is back at the bottom.
    pub down: f64,
    /// A frame less sure than this is ignored.
    pub min_confidence: f64,
}

/// Upsee's own.
pub(crate) const THRESHOLDS: Thresholds = Thresholds {
    up: 0.05,
    down: 0.15,
    min_confidence: 0.4,
};

/// Which way the counter last turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Down,
    Up,
}

/// Upsee's counter: a rep is a rise past `up`, and the next one needs a drop past `down` first.
#[derive(Clone, Debug)]
struct Counter {
    thresholds: Thresholds,
    phase: Phase,
    reps: u32,
}

impl Counter {
    const fn new(thresholds: Thresholds) -> Self {
        Self {
            thresholds,
            phase: Phase::Down,
            reps: 0,
        }
    }

    /// Reads one frame's pose; the new total when it completes a rep.
    fn observe(&mut self, pose: &Pose) -> Option<u32> {
        if pose.confidence() < self.thresholds.min_confidence {
            return None;
        }
        let hang = pose.hang();
        match self.phase {
            Phase::Down if hang < self.thresholds.up => {
                self.phase = Phase::Up;
                self.reps = self.reps.saturating_add(1);
                Some(self.reps)
            }
            Phase::Up if hang > self.thresholds.down => {
                self.phase = Phase::Down;
                None
            }
            Phase::Down | Phase::Up => None,
        }
    }
}

/// A place in the square frame, from 0 at the top left to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// The end of a limb `length` long that swings `angle` radians out from straight down.
    fn swing(self, length: f64, angle: f64) -> Self {
        Self {
            x: angle.sin().mul_add(length, self.x),
            y: angle.cos().mul_add(length, self.y),
        }
    }
}

/// An arm and a leg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limbs {
    pub shoulder: Point,
    pub elbow: Point,
    pub wrist: Point,
    /// Where the hand holds the bar.
    pub grip: Point,
    pub hip: Point,
    pub knee: Point,
    pub ankle: Point,
}

/// The stick figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    pub head: Point,
    pub neck: Point,
    pub pelvis: Point,
    /// Its right side, which is on the picture's left, then its left.
    pub limbs: [Limbs; 2],
}

/// The bar's height in the frame.
pub(crate) const BAR: f64 = WRIST - HAND;
/// The head's radius.
pub(crate) const HEAD: f64 = 0.043;
const WRIST: f64 = 0.235;
const HAND: f64 = 0.024;
/// From the middle of the body to a wrist and to a shoulder.
const GRIP: f64 = 0.13;
const SHOULDER: f64 = 0.08;
const UPPER_ARM: f64 = 0.112;
const FOREARM: f64 = 0.108;
const NECK: f64 = 0.095;
const TORSO: f64 = 0.2;
const HIP: f64 = 0.05;
const THIGH: f64 = 0.145;
const SHIN: f64 = 0.14;

/// How far the figure hangs at the bottom and at the top of a rep.
const LOW: f64 = 0.2085;
const TOP: f64 = 0.018;

/// One move of the figure: from `from` to `to`, in milliseconds, to a hang of `hang`.
struct Move {
    from: f64,
    to: f64,
    hang: f64,
}

const fn moves(from: f64, to: f64, hang: f64) -> Move {
    Move { from, to, hang }
}

/// The figure's moves. It holds still in between.
const MOVES: [Move; 10] = [
    moves(3200.0, 5000.0, TOP),
    moves(5700.0, 7400.0, LOW),
    moves(9000.0, 10_700.0, TOP),
    moves(11_200.0, 12_000.0, 0.128),
    moves(12_000.0, 12_750.0, 0.072),
    moves(12_750.0, 13_500.0, 0.13),
    moves(13_500.0, 14_250.0, 0.068),
    moves(15_100.0, 16_300.0, LOW),
    moves(22_500.0, 24_200.0, TOP),
    moves(24_900.0, 26_600.0, LOW),
];

/// How far `time` is from `from` to `from + lasts`, from 0 to 1.
pub(crate) fn part(time: f64, from: f64, lasts: f64) -> f64 {
    ((time - from) / lasts).clamp(0.0, 1.0)
}

/// The same with no jerk at either end.
fn eased(time: f64, from: f64, lasts: f64) -> f64 {
    let part = part(time, from, lasts);
    part * part * part * part.mul_add(part.mul_add(6.0, -15.0), 10.0)
}

/// How far the figure hangs at `time`, in milliseconds.
fn hang_at(time: f64) -> f64 {
    MOVES.iter().fold(LOW, |hang, next| {
        let moved = eased(time, next.from, next.to - next.from);
        (next.hang - hang).mul_add(moved, hang)
    })
}

/// How out of focus the picture is at `time`, from 0 to 1.
pub(crate) fn blur(time: f64) -> f64 {
    eased(time, 17_400.0, 900.0) * (1.0 - eased(time, 21_000.0, 900.0))
}

/// How far the model's points have slid off the blurred body at `time`, from 0 to 1.
fn slip(time: f64) -> f64 {
    eased(time, 18_000.0, 900.0) * (1.0 - eased(time, 20_350.0, 750.0))
}

/// The elbow between a shoulder and a wrist, bent outward on `side`: -1 for the picture's left and
/// 1 for its right.
fn elbow(shoulder: Point, wrist: Point, side: f64) -> Point {
    let (across, down) = (wrist.x - shoulder.x, wrist.y - shoulder.y);
    let reach = across.hypot(down);
    let along =
        (UPPER_ARM.mul_add(UPPER_ARM, -(FOREARM * FOREARM)) + reach * reach) / (2.0 * reach);
    let out = UPPER_ARM
        .mul_add(UPPER_ARM, -(along * along))
        .max(0.0)
        .sqrt()
        * side;
    Point {
        x: shoulder.x + (across * along - down * out) / reach,
        y: shoulder.y + (down * along + across * out) / reach,
    }
}

impl Body {
    /// The figure at `time`, in milliseconds. Its body and legs trail the pull.
    pub(crate) fn at(time: f64) -> Self {
        let trail = |ago: f64| hang_at(time - ago) - hang_at(time - ago - 200.0);
        let (torso, thigh, shin) = (trail(40.0), trail(140.0), trail(240.0));
        let neck = Point {
            x: thigh.mul_add(0.08, 0.5),
            y: WRIST + hang_at(time),
        };
        let pelvis = neck.swing(TORSO, torso * 0.5);
        let limbs = |side: f64| {
            let shoulder = Point {
                x: side.mul_add(SHOULDER, neck.x),
                y: neck.y,
            };
            let wrist = Point {
                x: side.mul_add(GRIP, 0.5),
                y: WRIST,
            };
            let hip = Point {
                x: side.mul_add(HIP, pelvis.x),
                y: pelvis.y,
            };
            let knee = hip.swing(THIGH, side * (0.07 - thigh * 1.4) + thigh * 1.5);
            Limbs {
                shoulder,
                elbow: elbow(shoulder, wrist, side),
                wrist,
                grip: Point { x: wrist.x, y: BAR },
                hip,
                knee,
                ankle: knee.swing(SHIN, side * (shin * 2.0 - 0.05) + shin * 2.6),
            }
        };
        Self {
            head: Point {
                x: neck.x - torso * 0.05,
                y: neck.y - NECK,
            },
            neck,
            pelvis,
            limbs: [limbs(-1.0), limbs(1.0)],
        }
    }
}

/// The points of one arm as the model reports them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arm {
    pub shoulder: Keypoint,
    pub elbow: Keypoint,
    pub wrist: Keypoint,
}

/// What the model reports of the figure: its own points, except while the picture is out of focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    pub head: Keypoint,
    /// In the order of [`Body::limbs`].
    pub arms: [Arm; 2],
}

impl Reading {
    /// The reading at `time`, in milliseconds.
    pub(crate) fn at(time: f64) -> Self {
        let body = Body::at(time);
        let (blur, slip) = (blur(time), slip(time));
        let read = |Point { x, y }: Point, slid: Point| Keypoint {
            x: slid.x.mul_add(slip, x),
            y: slid.y.mul_add(slip, y),
            confidence: x.mul_add(20.0, time / 700.0).sin().mul_add(0.03, 0.88)
                - blur * (x * 40.0).sin().mul_add(0.05, 0.66),
        };
        let up = |y: f64| Point { x: 0.0, y: -y };
        let [right, left] = body.limbs;
        let arm = |limbs: Limbs, side: f64| Arm {
            shoulder: read(
                limbs.shoulder,
                Point {
                    x: side * 0.02,
                    y: side.mul_add(-0.006, -0.175),
                },
            ),
            elbow: read(limbs.elbow, up(side.mul_add(0.0025, 0.0475))),
            wrist: read(limbs.wrist, up(0.0)),
        };
        Self {
            head: read(body.head, up(0.04)),
            arms: [arm(right, -1.0), arm(left, 1.0)],
        }
    }

    /// The four points Upsee keeps.
    pub(crate) fn pose(&self) -> Pose {
        let [right, left] = self.arms;
        Pose {
            left_shoulder: left.shoulder,
            right_shoulder: right.shoulder,
            left_wrist: left.wrist,
            right_wrist: right.wrist,
        }
    }
}

/// What the rule made of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The model wasn't sure enough of it.
    Ignored,
    /// It completed a rep.
    Counted,
    /// It got the counter ready for the next one.
    Ready,
    /// It changed nothing.
    Nothing,
}

/// A frame of the figure and where the counter stood after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// When it was taken, in milliseconds.
    pub time: f64,
    pub hang: f64,
    pub verdict: Verdict,
    pub phase: Phase,
    pub reps: u32,
}

/// How many frames the camera takes a second.
const RATE: u32 = 30;
/// Where the last scene ends, in milliseconds.
const END: u32 = 27_700;
/// The index of the last frame.
const LAST: u32 = END * RATE / 1000;

/// Every frame of the demo, read by one counter from the first to the last.
static FRAMES: LazyLock<Vec<Frame>> = LazyLock::new(|| {
    let mut counter = Counter::new(THRESHOLDS);
    (0..=LAST)
        .map(|frame| f64::from(frame) * 1000.0 / f64::from(RATE))
        .map(|time| {
            let pose = Reading::at(time).pose();
            let before = counter.phase;
            let total = counter.observe(&pose);
            let verdict = if pose.confidence() < THRESHOLDS.min_confidence {
                Verdict::Ignored
            } else if total.is_some() {
                Verdict::Counted
            } else if counter.phase != before {
                Verdict::Ready
            } else {
                Verdict::Nothing
            };
            Frame {
                time,
                hang: pose.hang(),
                verdict,
                phase: counter.phase,
                reps: counter.reps,
            }
        })
        .collect()
});

/// The frames taken after `from` and up to `to`, both in milliseconds.
pub(crate) fn frames(from: f64, to: f64) -> &'static [Frame] {
    /// What a time in seconds loses on its way to milliseconds.
    const SLACK: f64 = 1e-6;
    let index = |time: f64| FRAMES.partition_point(|frame| frame.time <= time + SLACK);
    FRAMES.get(index(from)..index(to)).unwrap_or_default()
}

/// The last frame taken by `time`, in milliseconds.
pub(crate) fn frame(time: f64) -> Option<&'static Frame> {
    frames(-1.0, time).last()
}

/// When the first and the last ignored frames were taken, in milliseconds.
pub(crate) fn ignored() -> (f64, f64) {
    let mut ignored = FRAMES
        .iter()
        .filter(|frame| frame.verdict == Verdict::Ignored)
        .map(|frame| frame.time);
    let first = ignored.next().unwrap_or_default();
    (first, ignored.next_back().unwrap_or(first))
}

/// A step of a scene.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// The part of the timeline it plays.
    pub stretch: Stretch,
    /// What is said of it.
    pub words: &'static str,
    /// The code behind it.
    pub code: &'static Excerpt,
    /// How the running line starts; `None` in [`OBSERVE`], where the frame picks it.
    line: Option<&'static str>,
}

impl Step {
    /// The index of the line that runs at `time`, in milliseconds.
    pub(crate) fn line(&self, time: f64) -> Option<usize> {
        /// How long a count and a drop stay lit, in milliseconds, so they can be read.
        const LIT: f64 = 1100.0;
        if let Some(line) = self.line {
            return self.code.line(line, 0);
        }
        let is_ignored = frame(time).is_some_and(|now| now.verdict == Verdict::Ignored);
        let last = frames(time - LIT, time)
            .iter()
            .rev()
            .map(|frame| frame.verdict)
            .find(|verdict| matches!(verdict, Verdict::Counted | Verdict::Ready));
        let line = match last {
            _ if is_ignored => "return None;",
            Some(Verdict::Counted) => "self.reps = ",
            Some(Verdict::Ready) => "self.phase = Phase::Down;",
            Some(Verdict::Ignored | Verdict::Nothing) | None => "_ => None",
        };
        self.code.line(line, 0)
    }
}

const fn step(
    (from, to): (u32, u32),
    code: &'static Excerpt,
    line: Option<&'static str>,
    words: &'static str,
) -> Step {
    Step {
        stretch: Stretch { from, to },
        words,
        code,
        line,
    }
}

const fn ruled(stretch: (u32, u32), words: &'static str) -> Step {
    step(stretch, &OBSERVE, None, words)
}

struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "One rep",
            summary: "The count goes up once, at the top.",
        },
        steps: &[
            step(
                (0, 2900),
                &KEYPOINTS,
                Some("Ok(Pose {"),
                "Of the model's 17 points, the counter reads four.",
            ),
            step(
                (2900, 4250),
                &HANG,
                Some("f32::midpoint"),
                "Hang is how far the shoulders are below the wrists.",
            ),
            ruled(
                (4250, 5750),
                "Under 0.05 is the top of a rep, and it counts.",
            ),
            ruled(
                (5750, 8600),
                "Past 0.15 on the way down, the next rep can count.",
            ),
        ],
    },
    Scene {
        heading: Heading {
            name: "A wobble",
            summary: "A gap between two thresholds keeps a wobble from counting twice.",
        },
        steps: &[
            ruled((8600, 11_100), "A second rep counts at the top."),
            ruled(
                (11_100, 14_900),
                "Then the body bobs between 0.05 and 0.15, and nothing counts.",
            ),
            ruled(
                (14_900, 17_100),
                "Only a full drop gets the counter ready again.",
            ),
        ],
    },
    Scene {
        heading: Heading {
            name: "A bad frame",
            summary: "A frame the model isn't sure of can't change the count.",
        },
        steps: &[
            ruled(
                (17_100, 18_800),
                "The picture blurs, and confidence falls under 0.4.",
            ),
            ruled(
                (18_800, 20_200),
                "The shoulders read as a top, but the frame is ignored.",
            ),
            ruled(
                (20_200, 22_300),
                "The picture clears, and the count hasn't moved.",
            ),
            ruled((22_300, END), "The next real rep counts."),
        ],
    },
];

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Upsee {}

impl Upsee {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }

    /// Everything that is said.
    pub(crate) fn words() -> Vec<String> {
        let steps = SCENES.iter().flat_map(|scene| scene.steps);
        steps.map(|step| step.words.to_string()).collect()
    }
}

impl Script for Upsee {
    /// The frame on show picks the line.
    const PLACES_CODE: bool = true;
    const RESUMES: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let moving = step.stretch.length();
        Some(Cue {
            code: step.code,
            line: step.line(step.stretch.to.into()),
            moving,
            // The figure plays straight on into the next step.
            reading: moving.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    /// Each excerpt with the file it quotes, kept whole in `tests/upsee`, and that file's git blob
    /// id in Upsee's repository at 7c2aa4b.
    const SOURCES: [(&Excerpt, &str, &str); 3] = [
        (
            &KEYPOINTS,
            "movenet.rs.txt",
            "081b42463981196353605c7a764e41096558ddaa",
        ),
        (
            &HANG,
            "domain.rs.txt",
            "d5bf70f0781f096be42d756a213bac2056983f0b",
        ),
        (
            &OBSERVE,
            "domain.rs.txt",
            "d5bf70f0781f096be42d756a213bac2056983f0b",
        ),
    ];

    /// A pose with the given hang, every point as sure as `confidence`.
    fn pose(hang: f64, confidence: f64) -> Pose {
        let point = |y| Keypoint {
            x: 0.5,
            y,
            confidence,
        };
        Pose {
            left_shoulder: point(0.5 + hang),
            right_shoulder: point(0.5 + hang),
            left_wrist: point(0.5),
            right_wrist: point(0.5),
        }
    }

    /// What `counter` returns for each of `poses`, a hang and a confidence.
    fn feed(counter: &mut Counter, poses: &[(f64, f64)]) -> Vec<Option<u32>> {
        let read = |&(hang, sure)| counter.observe(&pose(hang, sure));
        poses.iter().map(read).collect()
    }

    /// Whether `quoted` is `source` with the same indent off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source.iter().zip(quoted).all(|(source, quoted)| {
                source.is_empty() && quoted.is_empty()
                    || source.strip_prefix(indent) == Some(*quoted)
            })
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/upsee");
        for (excerpt, file, _) in SOURCES {
            let source = std::fs::read_to_string(dir.join(file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            let quoted: Vec<&str> = excerpt.code.lines().collect();
            let mut windows = source.windows(quoted.len());
            assert!(
                windows.any(|lines| quotes(lines, &quoted)),
                "not in {file}:\n{}",
                excerpt.code
            );
        }
    }

    #[test]
    fn the_sources_are_the_files_upsee_s_history_holds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/upsee");
        for (_, file, blob) in SOURCES {
            let output = Command::new("git")
                .args(["hash-object", "--no-filters"])
                .arg(dir.join(file))
                .output()
                .unwrap();
            let id = String::from_utf8(output.stdout).unwrap();
            assert_eq!(id.trim(), blob, "{file}");
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line_and_fits() {
        let counts = SOURCES.map(|(excerpt, ..)| excerpt.code.lines().count());
        assert_eq!(counts.into_iter().max(), Some(LINES));
        for (excerpt, ..) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }

    // These eight, down to `thresholds_are_the_callers`, are Upsee's own cases for the counter.

    #[test]
    fn hang_is_how_far_the_shoulders_sit_below_the_wrists() {
        let at = |y| Keypoint {
            x: 0.5,
            y,
            confidence: 1.0,
        };
        let pose = Pose {
            left_shoulder: at(0.6),
            right_shoulder: at(0.8),
            left_wrist: at(0.4),
            right_wrist: at(0.2),
        };
        assert!((pose.hang() - 0.4).abs() < 1e-6);
    }

    #[test]
    fn confidence_is_the_mean_of_the_four() {
        let mut pose = pose(0.0, 1.0);
        pose.left_wrist.confidence = 0.0;
        assert!((pose.confidence() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn a_rise_from_the_bottom_counts_one_rep() {
        let mut counter = Counter::new(THRESHOLDS);
        let told = feed(&mut counter, &[(0.3, 1.0), (0.02, 1.0)]);
        assert_eq!(told, [None, Some(1)]);
        assert_eq!(counter.reps, 1);
    }

    #[test]
    fn staying_at_the_top_does_not_count_again() {
        let mut counter = Counter::new(THRESHOLDS);
        assert_eq!(feed(&mut counter, &[(0.02, 1.0)]), [Some(1)]);
        assert_eq!(feed(&mut counter, &[(0.01, 1.0); 10]), [None; 10]);
        assert_eq!(counter.reps, 1);
    }

    #[test]
    fn the_next_rep_needs_a_full_drop_first() {
        let mut counter = Counter::new(THRESHOLDS);
        let poses = [0.02, 0.10, 0.02, 0.20, 0.02].map(|hang| (hang, 1.0));
        let told = [Some(1), None, None, None, Some(2)];
        assert_eq!(feed(&mut counter, &poses), told);
    }

    #[test]
    fn a_wobble_inside_the_band_flips_nothing() {
        let mut counter = Counter::new(THRESHOLDS);
        let poses = [0.10, 0.08, 0.12, 0.06, 0.14].map(|hang| (hang, 1.0));
        assert_eq!(feed(&mut counter, &poses), [None; 5]);
        assert_eq!(counter.reps, 0);
    }

    #[test]
    fn a_low_confidence_frame_is_ignored_whatever_it_shows() {
        let mut counter = Counter::new(THRESHOLDS);
        assert_eq!(feed(&mut counter, &[(0.02, 0.39)]), [None]);
        assert_eq!(counter.reps, 0);
        let poses = [(0.02, 0.4), (0.30, 0.1), (0.02, 1.0)];
        assert_eq!(feed(&mut counter, &poses), [Some(1), None, None]);
    }

    #[test]
    fn thresholds_are_the_callers() {
        let mut counter = Counter::new(Thresholds {
            up: 0.5,
            down: 0.9,
            min_confidence: 0.0,
        });
        let poses = [0.45, 0.85, 0.45, 0.95, 0.45].map(|hang| (hang, 0.0));
        let told = [Some(1), None, None, None, Some(2)];
        assert_eq!(feed(&mut counter, &poses), told);
    }

    /// The verdicts between two times that aren't [`Verdict::Nothing`], each run of them once.
    fn verdicts((from, to): (u32, u32)) -> Vec<Verdict> {
        let frames = frames(from.into(), to.into()).iter();
        let mut verdicts: Vec<Verdict> = frames
            .map(|frame| frame.verdict)
            .filter(|&verdict| verdict != Verdict::Nothing)
            .collect();
        verdicts.dedup();
        verdicts
    }

    #[test]
    fn what_is_said_of_each_step_is_what_the_rule_does_in_it() {
        let expected: [&[&[Verdict]]; 3] = [
            &[&[], &[], &[Verdict::Counted], &[Verdict::Ready]],
            &[&[Verdict::Counted], &[], &[Verdict::Ready]],
            &[
                &[Verdict::Ignored],
                &[Verdict::Ignored],
                &[Verdict::Ignored],
                &[Verdict::Counted, Verdict::Ready],
            ],
        ];
        for (scene, expected) in SCENES.iter().zip(expected) {
            assert_eq!(scene.steps.len(), expected.len());
            for (step, expected) in scene.steps.iter().zip(expected) {
                let Stretch { from, to } = step.stretch;
                assert_eq!(verdicts((from, to)), *expected, "{}", step.words);
            }
        }
        assert_eq!(frame(END.into()).unwrap().reps, 3);
    }

    #[test]
    fn the_wobble_stays_in_the_gap_and_the_bad_read_would_have_counted() {
        for frame in frames(12_000.0, 14_900.0) {
            assert!(frame.hang > THRESHOLDS.up && frame.hang < THRESHOLDS.down);
        }
        let bad = frame(20_000.0).unwrap();
        assert_eq!(bad.phase, Phase::Down);
        assert!(bad.hang < THRESHOLDS.up, "{}", bad.hang);
    }

    #[test]
    fn the_steps_play_the_timeline_without_a_gap() {
        let steps = SCENES.iter().flat_map(|scene| scene.steps);
        let end = steps.fold(0, |at, step| {
            assert_eq!(step.stretch.from, at, "{}", step.words);
            step.stretch.to
        });
        assert_eq!(end, END);
    }

    #[test]
    fn every_step_has_a_running_line_all_along() {
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            for time in (step.stretch.from..=step.stretch.to).step_by(50) {
                assert!(step.line(time.into()).is_some(), "{} at {time}", step.words);
            }
        }
    }

    #[test]
    fn no_bone_ever_changes_length_and_nothing_jumps() {
        let away = |from: Point, to: Point| (from.x - to.x).hypot(from.y - to.y);
        let mut last = Body::at(0.0);
        for time in (0..=END).step_by(16) {
            let body = Body::at(time.into());
            for (now, before) in body.limbs.iter().zip(last.limbs) {
                for (from, to, length) in [
                    (now.shoulder, now.elbow, UPPER_ARM),
                    (now.elbow, now.wrist, FOREARM),
                    (now.hip, now.knee, THIGH),
                    (now.knee, now.ankle, SHIN),
                ] {
                    assert!((away(from, to) - length).abs() < 1e-6, "at {time}");
                }
                for (now, before) in [
                    (now.shoulder, before.shoulder),
                    (now.elbow, before.elbow),
                    (now.ankle, before.ankle),
                ] {
                    assert!(away(now, before) < 0.01, "at {time}");
                }
            }
            last = body;
        }
    }
}
