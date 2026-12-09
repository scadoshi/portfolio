//! Three Magic cards fanned like a hand. A card lifts and tilts toward the
//! pointer, can be pulled out and dragged, and springs back to its place when
//! let go.

use dioxus::prelude::*;

/// One card of the hand.
struct Card {
    src: Asset,
    alt: &'static str,
    /// Sideways shift from the center in the fan, in px at full size.
    shift: f64,
    /// Fan angle in degrees.
    angle: f64,
}

/// Left to right. The middle card sits raised; the sides tilt away from it.
const CARDS: [Card; 3] = [
    Card {
        src: asset!("/assets/cards/isshin328.jpg"),
        alt: "Isshin, Two Heavens as One, in its samurai showcase printing",
        shift: -80.0,
        angle: -12.0,
    },
    Card {
        src: asset!("/assets/cards/satya.jpg"),
        alt: "Satya, Aetherflux Genius",
        shift: 0.0,
        angle: 0.0,
    },
    Card {
        src: asset!("/assets/cards/themb-slx.jpg"),
        alt: "Themberchaud",
        shift: 80.0,
        angle: 12.0,
    },
];

/// The card width the tilt is measured against, in px; narrower screens draw
/// the cards smaller, which only softens the tilt.
const CARD_WIDTH: f64 = 210.0;
/// The card height, from the 488:680 scan.
const CARD_HEIGHT: f64 = 293.0;
/// The most a card tilts, in degrees, with the pointer at an edge.
const MAX_TILT: f64 = 10.0;

/// A card being pulled out: which one and how far the pointer has moved from
/// where it took hold.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pull {
    card: usize,
    from: (f64, f64),
    by: (f64, f64),
}

/// The degrees a card tilts for a pointer at `(x, y)` inside it: toward the
/// pointer, zero at the middle.
fn tilt(x: f64, y: f64) -> (f64, f64) {
    let across = (x / CARD_WIDTH - 0.5).clamp(-0.5, 0.5);
    let down = (y / CARD_HEIGHT - 0.5).clamp(-0.5, 0.5);
    (-down * 2.0 * MAX_TILT, across * 2.0 * MAX_TILT)
}

/// The fan of three cards.
#[component]
pub(crate) fn Hand() -> Element {
    let mut lit: Signal<Option<(usize, (f64, f64))>> = use_signal(|| None);
    let mut pull: Signal<Option<Pull>> = use_signal(|| None);
    rsx! {
        div {
            class: "hand",
            onpointermove: move |event| {
                if let Some(held) = pull() {
                    let at = event.client_coordinates();
                    pull.set(Some(Pull {
                        by: (at.x - held.from.0, at.y - held.from.1),
                        ..held
                    }));
                }
            },
            onpointerup: move |_| pull.set(None),
            onpointercancel: move |_| pull.set(None),
            onpointerleave: move |_| pull.set(None),
            for (i, card) in CARDS.iter().enumerate() {
                {
                    let held = pull().filter(|held| held.card == i);
                    let aim = lit().filter(|(on, _)| *on == i).map(|(_, aim)| aim);
                    let (rx, ry) = aim.unwrap_or((0.0, 0.0));
                    let (dx, dy) = held.map_or((0.0, 0.0), |held| held.by);
                    let state = match (held, aim) {
                        (Some(_), _) => " held",
                        (None, Some(_)) => " lit",
                        (None, None) => "",
                    };
                    rsx! {
                        div {
                            key: "{card.alt}",
                            class: "hand-card{state}",
                            style: "--x: {card.shift}px; --r: {card.angle}deg; --rx: {rx}deg; --ry: {ry}deg; --dx: {dx}px; --dy: {dy}px;",
                            onpointerenter: move |_| lit.set(Some((i, (0.0, 0.0)))),
                            onpointermove: move |event| {
                                let at = event.element_coordinates();
                                lit.set(Some((i, tilt(at.x, at.y))));
                            },
                            onpointerleave: move |_| lit.set(None),
                            onpointerdown: move |event| {
                                let at = event.client_coordinates();
                                pull.set(Some(Pull { card: i, from: (at.x, at.y), by: (0.0, 0.0) }));
                            },
                            img {
                                src: "{card.src}",
                                alt: "{card.alt}",
                                draggable: false,
                                width: "488",
                                height: "680",
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pointer_at_the_middle_does_not_tilt() {
        assert_eq!(tilt(CARD_WIDTH / 2.0, CARD_HEIGHT / 2.0), (0.0, 0.0));
    }

    #[test]
    fn the_card_tips_toward_the_pointer() {
        let (rx, ry) = tilt(CARD_WIDTH, 0.0);
        assert!(ry > 0.0, "right edge turns the right side away");
        assert!(rx > 0.0, "top edge tips the top back");
        assert!((ry - MAX_TILT).abs() < f64::EPSILON);
    }

    #[test]
    fn a_pointer_past_the_card_tilts_no_further() {
        assert_eq!(tilt(5.0 * CARD_WIDTH, 0.0), tilt(CARD_WIDTH, 0.0));
    }

    #[test]
    fn the_fan_is_symmetric() {
        let [left, middle, right] = &CARDS;
        assert_eq!(left.shift, -right.shift);
        assert_eq!(left.angle, -right.angle);
        assert_eq!((middle.shift, middle.angle), (0.0, 0.0));
    }
}
