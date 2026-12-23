//! Cairn's celebrations, which play over the whole page when the counter meets its goal: a level
//! up, confetti and party poppers. The pieces and their timings are Cairn's own
//! (`celebration.rs`).

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

/// The most that play at once. One more drops the oldest.
const MOST: usize = 8;

/// Confetti: how far across the page a piece starts in percent, its delay and its fall in
/// milliseconds, and its color.
const PIECES: [(u32, u32, u32, u8); 18] = [
    (4, 0, 1500, 0),
    (11, 210, 1750, 1),
    (18, 90, 1350, 2),
    (25, 400, 1600, 3),
    (31, 60, 1900, 0),
    (38, 300, 1450, 1),
    (44, 150, 1700, 2),
    (51, 480, 1550, 3),
    (57, 30, 1800, 0),
    (63, 260, 1400, 1),
    (69, 120, 1650, 2),
    (75, 420, 1500, 3),
    (81, 190, 1850, 0),
    (86, 70, 1600, 1),
    (91, 350, 1450, 2),
    (95, 240, 1750, 3),
    (8, 520, 1550, 2),
    (98, 440, 1650, 0),
];

/// Party poppers: how far across and up a piece flies in percent of the page, its spin in degrees,
/// its delay in milliseconds and its color. Mirrored for the other corner.
const POPS: [(i32, i32, i32, u32, u8); 14] = [
    (18, 62, 520, 0, 0),
    (30, 74, 380, 10, 1),
    (44, 58, 640, 22, 2),
    (55, 40, 300, 8, 3),
    (24, 80, 700, 34, 1),
    (38, 68, 450, 18, 0),
    (62, 30, 560, 44, 2),
    (14, 46, 260, 26, 3),
    (48, 76, 620, 4, 0),
    (34, 34, 340, 52, 2),
    (58, 66, 480, 14, 1),
    (22, 28, 700, 40, 3),
    (52, 54, 400, 30, 1),
    (28, 50, 580, 48, 0),
];

/// Level-up sparks: how far across the page in percent, the delay and the rise in milliseconds, and
/// the sideways drift in percent of the page.
const SPARKS: [(u32, u32, u32, i32); 12] = [
    (12, 0, 620, -3),
    (24, 90, 700, 2),
    (35, 40, 560, -1),
    (46, 160, 680, 3),
    (54, 60, 640, -2),
    (63, 210, 720, 1),
    (72, 30, 600, -4),
    (81, 130, 660, 2),
    (89, 180, 580, -1),
    (18, 240, 700, 4),
    (58, 280, 620, -3),
    (77, 300, 680, 1),
];

/// One of Cairn's celebrations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The words, a beam up the page, and sparks with it. What Cairn plays unless told otherwise.
    LevelUp,
    /// Confetti falling from the top.
    Confetti,
    /// Two party poppers going off from the bottom corners.
    Poppers,
}

impl Kind {
    /// The one the `nth` goal plays, a different one each time.
    fn of(nth: u32) -> Self {
        match nth % 3 {
            0 => Self::LevelUp,
            1 => Self::Confetti,
            _ => Self::Poppers,
        }
    }

    /// How long it stays on the page, in milliseconds: until its last piece has landed.
    fn lingers(self) -> u32 {
        match self {
            Self::LevelUp => 1100,
            Self::Confetti => 2200,
            Self::Poppers => 2400,
        }
    }
}

/// Which of the three tints the `nth` goal's level up takes, another each time one plays.
fn tint(nth: u32) -> u32 {
    (nth / 3).wrapping_mul(2) % 3
}

/// What is playing, oldest first, by which goal set it off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Celebrations {
    playing: Signal<Vec<u32>>,
    met: Signal<u32>,
}

/// No celebration playing yet.
pub(crate) fn use_celebrations() -> Celebrations {
    Celebrations {
        playing: use_signal(Vec::new),
        met: use_signal(|| 0),
    }
}

impl Celebrations {
    /// Plays the next one, over any still running.
    pub(crate) fn celebrate(mut self) {
        let nth = *self.met.peek();
        self.met.set(nth.wrapping_add(1));
        let mut playing = self.playing.write();
        if playing.len() >= MOST {
            playing.remove(0);
        }
        playing.push(nth);
    }
}

/// Draws everything that is playing, each in a layer of its own.
#[component]
pub(crate) fn CelebrationLayers(celebrations: Celebrations) -> Element {
    rsx! {
        for nth in celebrations.playing.read().iter().copied() {
            Celebration { key: "{nth}", nth, playing: celebrations.playing }
        }
    }
}

/// One celebration, which takes itself off the list once it has had its time.
#[component]
fn Celebration(nth: u32, playing: Signal<Vec<u32>>) -> Element {
    let kind = Kind::of(nth);
    use_hook(move || {
        let mut playing = playing;
        spawn(async move {
            TimeoutFuture::new(kind.lingers()).await;
            playing.write().retain(|other| *other != nth);
        });
    });
    match kind {
        Kind::LevelUp => rsx! {
            div { class: "celebrate celebrate-levelup tint-{tint(nth)}", aria_hidden: "true",
                div { class: "levelup-beam" }
                for (i, (x, delay, rise, drift)) in SPARKS.into_iter().enumerate() {
                    svg {
                        key: "{i}",
                        class: "levelup-spark",
                        style: "left: {x}%; animation-delay: {delay}ms; animation-duration: {rise}ms; --drift: {drift}vw",
                        circle { cx: "50%", cy: "50%", r: "50%" }
                    }
                }
                div { class: "levelup-word", "LEVEL UP" }
            }
        },
        Kind::Confetti => rsx! {
            div { class: "celebrate", aria_hidden: "true",
                for (i, (x, delay, fall, color)) in PIECES.into_iter().enumerate() {
                    svg {
                        key: "{i}",
                        class: "confetti-piece confetti-color-{color}",
                        style: "left: {x}%; animation-delay: {delay}ms; animation-duration: {fall}ms",
                        rect { width: "100%", height: "100%", rx: "0.1rem" }
                    }
                }
            }
        },
        Kind::Poppers => rsx! {
            div { class: "celebrate", aria_hidden: "true",
                for (side, sign) in [("left", 1), ("right", -1)] {
                    div { key: "{side}", class: "popper popper-{side}",
                        for (i, (across, up, spin, delay, color)) in POPS.into_iter().enumerate() {
                            // A single transform moves in a straight line, so the outer element
                            // goes across and the inner one up and down, which adds up to an arc.
                            div {
                                key: "{i}",
                                class: "popper-arc",
                                style: "--dx: {across.saturating_mul(sign)}vw; animation-delay: {delay}ms",
                                svg {
                                    class: "popper-bit confetti-color-{color}",
                                    style: "--dy: -{up}vh; --spin: {spin}deg; animation-delay: {delay}ms",
                                    rect { width: "100%", height: "100%", rx: "0.1rem" }
                                }
                            }
                        }
                    }
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_goal_in_a_row_plays_another_and_the_first_is_the_level_up() {
        assert_eq!(Kind::of(0), Kind::LevelUp);
        for nth in 0..6 {
            assert_ne!(Kind::of(nth), Kind::of(nth + 1), "{nth}");
        }
    }

    #[test]
    fn three_level_ups_in_a_row_take_three_tints() {
        assert_eq!([0, 3, 6].map(tint), [0, 2, 1]);
    }

    #[test]
    fn every_piece_lands_before_its_layer_goes() {
        let confetti = PIECES.iter().map(|(_, delay, fall, _)| delay + fall).max();
        assert!(confetti <= Some(Kind::Confetti.lingers()), "{confetti:?}");
        let sparks = SPARKS.iter().map(|(_, delay, rise, _)| delay + rise).max();
        assert!(sparks <= Some(Kind::LevelUp.lingers()), "{sparks:?}");
        let poppers = POPS.iter().map(|(.., delay, _)| delay + 1900).max();
        assert!(poppers <= Some(Kind::Poppers.lingers()), "{poppers:?}");
    }
}
