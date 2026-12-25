//! The directions a card can be swiped and the distance that counts, from Zwipe's `swipe_stack.rs`.

/// A drag this far along its axis, in pixels, commits; the app's distance.
pub(crate) const COMMIT_PX: f64 = 90.0;

/// A direction a card can be swiped, down being the host's undo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Swipe {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Up.
    Up,
    /// Down, which never moves the card.
    Down,
}
