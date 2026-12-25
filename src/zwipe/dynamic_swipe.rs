//! What Zwipe makes of a release: the lines of its `dynamic_swipe.rs` that decide it, as they are.
//! A test holds them to a copy of that file.

use super::card_motion::{self, TrailPoint, Velocity};
use super::swipe_stack::Swipe;

/// A release this far from where it started, in pixels, throws the card even when it is not a
/// flick: the stack's own commit distance.
pub(crate) const COMMIT_PX: f64 = super::swipe_stack::COMMIT_PX;

/// How close to an axis, in degrees, a release must point to count as that direction.
pub(crate) const SECTOR_DEG: f64 = 35.0;

/// A release nearer than this to its press, in pixels, is a tap.
pub(crate) const TAP_PX: f64 = 10.0;

/// How fast a release that is not a flick throws the card, in pixels per second.
pub(crate) const SLOW_THROW: f64 = 1400.0;

/// How a press on the top card ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The pointer let go.
    LetGo,
    /// Something took the pointer away: a system gesture, an alert.
    Cancelled,
}

/// The end of a press on the top card, and all that decides what it comes to.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Release {
    /// How it ended.
    pub(crate) ending: Ending,
    /// Where it pressed, client px.
    pub(crate) from: (f64, f64),
    /// Where it let go, client px.
    pub(crate) to: (f64, f64),
    /// When it let go, in the page's milliseconds.
    pub(crate) at_ms: f64,
    /// The pointer's last moves, the release among them.
    pub(crate) trail: Vec<TrailPoint>,
    /// The directions the stack allows.
    pub(crate) allowed: Vec<Swipe>,
}

/// What the script does with the card a press let go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Outcome {
    /// A tap: the card is at rest again.
    Tap,
    /// The card springs home.
    Spring,
    /// The card springs home and the host undoes its last swipe.
    Undo,
    /// The card flies off this way at this velocity.
    Throw(Swipe, Velocity),
}

impl Release {
    /// What the release comes to. A cancelled press was never let go, so it only springs back.
    pub(crate) fn outcome(&self) -> Outcome {
        if self.ending == Ending::Cancelled {
            return Outcome::Spring;
        }
        let (x, y) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let far = x.hypot(y);
        if far < TAP_PX {
            return Outcome::Tap;
        }
        let slow = || {
            (far >= COMMIT_PX).then(|| Velocity {
                x: x / far * SLOW_THROW,
                y: y / far * SLOW_THROW,
            })
        };
        let Some(velocity) = card_motion::flick(&self.trail, self.at_ms).or_else(slow) else {
            return Outcome::Spring;
        };
        match direction(velocity).filter(|swipe| self.allowed.contains(swipe)) {
            Some(Swipe::Down) => Outcome::Undo,
            Some(swipe @ (Swipe::Left | Swipe::Right | Swipe::Up)) => {
                Outcome::Throw(swipe, velocity)
            }
            None => Outcome::Spring,
        }
    }
}

/// The direction a velocity points, by its angle up from the right: within [`SECTOR_DEG`] of an
/// axis, or `None` in the dead zone between two.
pub(crate) fn direction(velocity: Velocity) -> Option<Swipe> {
    pub(crate) const RIGHT_LOW: f64 = -SECTOR_DEG;
    pub(crate) const UP_LOW: f64 = 90.0 - SECTOR_DEG;
    pub(crate) const UP_HIGH: f64 = 90.0 + SECTOR_DEG;
    pub(crate) const LEFT_LOW: f64 = 180.0 - SECTOR_DEG;
    pub(crate) const LEFT_HIGH: f64 = SECTOR_DEG - 180.0;
    pub(crate) const DOWN_LOW: f64 = -90.0 - SECTOR_DEG;
    pub(crate) const DOWN_HIGH: f64 = SECTOR_DEG - 90.0;
    match (-velocity.y).atan2(velocity.x).to_degrees() {
        RIGHT_LOW..=SECTOR_DEG => Some(Swipe::Right),
        UP_LOW..=UP_HIGH => Some(Swipe::Up),
        LEFT_LOW.. | ..=LEFT_HIGH => Some(Swipe::Left),
        DOWN_LOW..=DOWN_HIGH => Some(Swipe::Down),
        _ => None,
    }
}
