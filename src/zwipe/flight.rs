//! The parts of a swipe that Zwipe still runs in JavaScript, in Rust: the trail a held card keeps,
//! the way a thrown one flies off and the spring that brings one home. The tests hold them to
//! numbers from Zwipe's own script.

use super::card_motion::{TrailPoint, Velocity};

/// How long a thrown card flies, in milliseconds.
pub(crate) const FLY_MS: f64 = 420.0;
/// How long a card takes to spring home, in milliseconds.
pub(crate) const SPRING_MS: f64 = 300.0;
/// How far a card turns when it is dragged its own width across, in degrees.
const TURN_PER_WIDTH: f64 = 24.0;
/// How much of a trail's end a speed is read over, in milliseconds.
const WINDOW_MS: f64 = 80.0;
/// The shortest stretch of trail that has a speed, in seconds.
const MIN_SPAN_S: f64 = 0.012;
/// How fast a thrown card falls, in pixels per second squared.
const GRAVITY: f64 = 3000.0;
/// How far past the edge a card has to be to be gone, in pixels.
const MARGIN: f64 = 8.0;

/// Where a card is, in pixels and degrees off its rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub x: f64,
    pub y: f64,
    pub turn: f64,
}

impl Pose {
    /// `share` of the way out from rest to here.
    pub(crate) fn scaled(self, share: f64) -> Self {
        Self {
            x: self.x * share,
            y: self.y * share,
            turn: self.turn * share,
        }
    }

    /// Whether this is the card's rest.
    pub(crate) fn is_rest(self) -> bool {
        self.x.abs() < 0.05 && self.y.abs() < 0.05 && self.turn.abs() < 0.05
    }
}

/// Where the top card rests in the window, in client pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Room {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub window: (f64, f64),
}

impl Room {
    /// How many degrees a card turns for each pixel it moves across, held `above` its middle or
    /// below it.
    pub(crate) fn turn_per_px(self, above: bool) -> f64 {
        let turn = TURN_PER_WIDTH / self.width.max(1.0);
        if above { turn } else { -turn }
    }
}

/// Adds a move to a trail, which keeps twice [`WINDOW_MS`] of them.
pub(crate) fn note(trail: &mut Vec<TrailPoint>, point: TrailPoint) {
    trail.push(point);
    while trail.len() > 2
        && trail
            .first()
            .is_some_and(|first| point.at_ms - first.at_ms > WINDOW_MS * 2.0)
    {
        trail.remove(0);
    }
}

/// Closes a trail with the release, when it is not where the last move was.
pub(crate) fn let_go(trail: &mut Vec<TrailPoint>, point: TrailPoint) {
    let is_there = |last: &TrailPoint| {
        last.x.to_bits() == point.x.to_bits() && last.y.to_bits() == point.y.to_bits()
    };
    if !trail.last().is_some_and(is_there) {
        note(trail, point);
    }
}

/// How fast a trail moves at `now_ms`, in pixels per second, read as a flick's speed is but for
/// any stroke, so the page can show one that is too slow.
pub(crate) fn speed(trail: &[TrailPoint], now_ms: f64) -> f64 {
    let Some(last) = trail.last() else {
        return 0.0;
    };
    let first = trail
        .iter()
        .rfind(|p| last.at_ms - p.at_ms >= WINDOW_MS)
        .or_else(|| trail.first());
    let Some(first) = first else {
        return 0.0;
    };
    let span_s = (last.at_ms - first.at_ms) / 1000.0;
    if now_ms - last.at_ms > WINDOW_MS / 2.0 || span_s < MIN_SPAN_S {
        return 0.0;
    }
    (last.x - first.x).hypot(last.y - first.y) / span_s
}

/// The way a thrown card flies: at the throw's velocity, arcing down, turning on as it goes. A push
/// along the throw carries it out through the edge it was thrown at by the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flight {
    from: Pose,
    velocity: Velocity,
    turn_per_px: f64,
    push: Velocity,
}

impl Flight {
    /// The flight of a card let go at `from`, resting in `room`.
    pub(crate) fn new(room: Room, from: Pose, velocity: Velocity, turn_per_px: f64) -> Self {
        /// How often the push grows at most.
        const TRIES: u32 = 16;
        let speed = velocity.x.hypot(velocity.y);
        let along = Velocity {
            x: velocity.x / speed,
            y: velocity.y / speed,
        };
        let half = room.width.hypot(room.height) / 2.0 + MARGIN;
        let center = (room.left + room.width / 2.0, room.top + room.height / 2.0);
        let out = |at: f64, along: f64, size: f64| {
            if along > 0.0 {
                (size + half - at) / along
            } else if along < 0.0 {
                (-half - at) / along
            } else {
                f64::INFINITY
            }
        };
        let goes_across = out(center.0 + from.x, along.x, room.window.0)
            <= out(center.1 + from.y, along.y, room.window.1);
        let is_past = |pose: Pose| {
            let (at, along, size) = if goes_across {
                (center.0 + pose.x, along.x, room.window.0)
            } else {
                (center.1 + pose.y, along.y, room.window.1)
            };
            if along > 0.0 {
                at > size + half
            } else {
                at < -half
            }
        };
        let mut push = 0.0;
        let pushed = |push: f64| Self {
            from,
            velocity,
            turn_per_px,
            push: Velocity {
                x: push * along.x,
                y: push * along.y,
            },
        };
        for _ in 0..TRIES {
            if is_past(pushed(push).at(FLY_MS)) {
                break;
            }
            push = push * 1.5 + 1000.0;
        }
        pushed(push)
    }

    /// Where the card is `ms` into its flight.
    pub(crate) fn at(self, ms: f64) -> Pose {
        let s = ms / 1000.0;
        let x = self.velocity.x * s + self.push.x * s * s / 2.0;
        let y = self.velocity.y * s + (GRAVITY + self.push.y) * s * s / 2.0;
        Pose {
            x: self.from.x + x,
            y: self.from.y + y,
            turn: self.from.turn + x * self.turn_per_px,
        }
    }
}

/// `part` of the way along the CSS curve `cubic-bezier(x1, y1, x2, y2)`.
fn bezier((x1, y1): (f64, f64), (x2, y2): (f64, f64), part: f64) -> f64 {
    /// How often to halve the search for the point `part` along the curve.
    const HALVINGS: u32 = 30;
    let curve = |first: f64, second: f64, at: f64| {
        let left = 1.0 - at;
        3.0 * left * at * (left * first + at * second) + at * at * at
    };
    if part <= 0.0 {
        return 0.0;
    }
    if part >= 1.0 {
        return 1.0;
    }
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(low, high);
        if curve(x1, x2, middle) < part {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve(y1, y2, high)
}

/// How far home a card has sprung, `part` of the way through: past 1 and back.
pub(crate) fn spring(part: f64) -> f64 {
    bezier((0.34, 1.56), (0.64, 1.0), part)
}

/// CSS's `ease-out`.
pub(crate) fn ease_out(part: f64) -> f64 {
    bezier((0.0, 0.0), (0.58, 1.0), part)
}
