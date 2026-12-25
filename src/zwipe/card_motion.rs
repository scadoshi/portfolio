//! How Zwipe reads a release as a flick: the lines of its `card_motion.rs` that do it, as they are.
//! A test holds them to a copy of that file.

/// The slowest flick, in pixels per second.
const FLICK_SPEED: f64 = 800.0;

/// The shortest flick, in pixels.
const FLICK_PX: f64 = 36.0;

/// How much of a trail's end a flick is read over, in milliseconds.
const WINDOW_MS: f64 = 80.0;

/// The shortest stretch of trail that has a speed, in seconds.
const MIN_SPAN_S: f64 = 0.012;

/// How much of the way it went a flick must cover in a straight line, as a share.
const STRAIGHT: f64 = 0.85;

/// A place a held pointer was, in client pixels, and when, in the page's milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TrailPoint {
    /// When the pointer was here, ms.
    pub(crate) at_ms: f64,
    /// Client x, px.
    pub(crate) x: f64,
    /// Client y, px.
    pub(crate) y: f64,
}

impl TrailPoint {
    /// How far away `other` is, in pixels.
    fn distance(self, other: Self) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

/// A velocity in pixels per second, y growing down the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Velocity {
    /// Across, px/s.
    pub(crate) x: f64,
    /// Down, px/s.
    pub(crate) y: f64,
}

/// Reads a trail let go at `released_ms` as a flick, giving its velocity: at least
/// [`FLICK_SPEED`] over the last [`WINDOW_MS`] of moves (from the one at or before that span
/// starts, so a steady stroke reads steady), at least [`FLICK_PX`] far, on a near-straight path,
/// and still moving as it was let go. `None` when it is not one.
#[must_use]
pub(crate) fn flick(trail: &[TrailPoint], released_ms: f64) -> Option<Velocity> {
    let last = *trail.last()?;
    if released_ms - last.at_ms > WINDOW_MS / 2.0 {
        return None;
    }
    let start = trail
        .iter()
        .rposition(|p| last.at_ms - p.at_ms >= WINDOW_MS)
        .unwrap_or(0);
    let stroke = trail.get(start..)?;
    let first = *stroke.first()?;
    let span_s = (last.at_ms - first.at_ms) / 1000.0;
    if span_s < MIN_SPAN_S {
        return None;
    }
    let far = first.distance(last);
    let path: f64 = stroke
        .iter()
        .zip(stroke.iter().skip(1))
        .map(|(a, b)| a.distance(*b))
        .sum();
    if far / span_s < FLICK_SPEED || far < FLICK_PX || far < STRAIGHT * path {
        return None;
    }
    Some(Velocity {
        x: (last.x - first.x) / span_s,
        y: (last.y - first.y) / span_s,
    })
}
