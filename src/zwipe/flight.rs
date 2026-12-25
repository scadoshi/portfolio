//! How this page draws what the app's swipe came to: a thrown card on the path the app's JavaScript
//! gave, and the spring that brings one home, which in the app is its style sheet's.

/// How long a thrown card flies, in milliseconds.
pub(crate) const FLY_MS: f64 = 420.0;
/// How long a card takes to spring home, in milliseconds.
pub(crate) const SPRING_MS: f64 = 300.0;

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

    /// This pose moved by another.
    pub(crate) fn moved_by(self, by: Self) -> Self {
        Self {
            x: self.x + by.x,
            y: self.y + by.y,
            turn: self.turn + by.turn,
        }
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

/// A thrown card's way off the screen.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Flight {
    /// The points of the app's path, evenly apart in time.
    path: Vec<Pose>,
    /// How far the card stood from where its drag has it when it was let go. Gone by the end.
    off: Pose,
}

impl Flight {
    /// The flight along `path` of a card let go at `from`.
    pub(crate) fn new(path: Vec<Pose>, from: Pose) -> Self {
        let start = path.first().copied().unwrap_or(from);
        let off = from.moved_by(start.scaled(-1.0));
        Self { path, off }
    }

    /// Where the card is `ms` into its flight, which a browser draws straight from point to point.
    pub(crate) fn at(&self, ms: f64) -> Pose {
        let mut left = (ms / FLY_MS).clamp(0.0, 1.0);
        let off = self.off.scaled(1.0 - left);
        let last = u32::try_from(self.path.len().saturating_sub(1)).unwrap_or_default();
        left *= f64::from(last);
        for pair in self.path.windows(2) {
            if let [from, to] = pair {
                if left <= 1.0 {
                    let at = from.scaled(1.0 - left).moved_by(to.scaled(left));
                    return at.moved_by(off);
                }
                left -= 1.0;
            }
        }
        self.path.last().copied().unwrap_or_default().moved_by(off)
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
