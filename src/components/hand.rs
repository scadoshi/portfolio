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

/// The most a card tilts, in degrees, with the pointer at an edge.
const MAX_TILT: f64 = 10.0;

/// A card being pulled out: which pointer holds which card, where it took
/// hold and how far it has moved since.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pull {
    pointer: i32,
    card: usize,
    from: (f64, f64),
    by: (f64, f64),
}

/// A pointer over a card: where it is, as the tilt it asks for and as a
/// percentage of the card for the shine.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Aim {
    card: usize,
    tilt: (f64, f64),
    shine: (f64, f64),
}

/// The pull a press starts: only the primary button or a touch takes hold,
/// and only when nothing is held already, so a second finger or a right click
/// leaves the pull alone.
fn begin(
    held: Option<Pull>,
    pointer: i32,
    card: usize,
    primary: bool,
    at: (f64, f64),
) -> Option<Pull> {
    (held.is_none() && primary).then_some(Pull {
        pointer,
        card,
        from: at,
        by: (0.0, 0.0),
    })
}

/// The pull after the pointer moved to `at`. A different pointer changes
/// nothing.
fn follow(held: Pull, pointer: i32, at: (f64, f64)) -> Pull {
    if held.pointer == pointer {
        Pull {
            by: (at.0 - held.from.0, at.1 - held.from.1),
            ..held
        }
    } else {
        held
    }
}

/// Where a pointer at `(x, y)` inside a card of `size` points: the degrees it
/// tilts toward it, zero at the middle, and the position as percentages.
fn aim(card: usize, (x, y): (f64, f64), (width, height): (f64, f64)) -> Aim {
    let across = (x / width.max(1.0) - 0.5).clamp(-0.5, 0.5);
    let down = (y / height.max(1.0) - 0.5).clamp(-0.5, 0.5);
    Aim {
        card,
        tilt: (-down * 2.0 * MAX_TILT, across * 2.0 * MAX_TILT),
        shine: ((across + 0.5) * 100.0, (down + 0.5) * 100.0),
    }
}

/// The slot an event happened in, found from its target: Dioxus runs handlers
/// after the browser has finished dispatching, when the event's current target
/// is already gone.
#[cfg(target_arch = "wasm32")]
fn slot_of(event: &PointerEvent) -> Option<(web_sys::PointerEvent, web_sys::Element)> {
    use dioxus::web::WebEventExt;
    use web_sys::wasm_bindgen::JsCast;

    let web = event.try_as_web_event()?;
    let slot = web
        .target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest(".hand-slot")
        .ok()??;
    Some((web, slot))
}

/// The slot's laid-out size, which the tilt is measured against.
#[cfg(target_arch = "wasm32")]
fn size_of(event: &PointerEvent) -> (f64, f64) {
    slot_of(event).map_or((1.0, 1.0), |(_, slot)| {
        (
            f64::from(slot.client_width()),
            f64::from(slot.client_height()),
        )
    })
}

/// Takes the pointer for the slot under it, so a drag keeps following it
/// outside the card and the window. The browser drops the capture when the
/// pointer goes up.
#[cfg(target_arch = "wasm32")]
fn capture(event: &PointerEvent) {
    if let Some((web, slot)) = slot_of(event) {
        // A refused capture only means the drag stops at the card's edge.
        let _ = slot.set_pointer_capture(web.pointer_id());
    }
}

/// Without a browser there is no pointer to take.
#[cfg(not(target_arch = "wasm32"))]
fn capture(_event: &PointerEvent) {}

/// Without a browser there is no card to measure.
#[cfg(not(target_arch = "wasm32"))]
fn size_of(_event: &PointerEvent) -> (f64, f64) {
    (1.0, 1.0)
}

/// Whether `(x, y)` falls within a box of `size`.
fn inside((x, y): (f64, f64), (width, height): (f64, f64)) -> bool {
    (0.0..=width).contains(&x) && (0.0..=height).contains(&y)
}

/// The fan of three cards. Each slot holds still, so the hover area does not
/// move when its card lifts out from under the pointer.
#[component]
pub(crate) fn Hand() -> Element {
    let mut lit: Signal<Option<Aim>> = use_signal(|| None);
    let mut pull: Signal<Option<Pull>> = use_signal(|| None);
    rsx! {
        div { class: "hand",
            for (i, card) in CARDS.iter().enumerate() {
                {
                    let held = pull().filter(|held| held.card == i);
                    let aimed = lit().filter(|aimed| aimed.card == i);
                    let (rx, ry) = aimed.map_or((0.0, 0.0), |aimed| aimed.tilt);
                    let (sx, sy) = aimed.map_or((50.0, 50.0), |aimed| aimed.shine);
                    let (dx, dy) = held.map_or((0.0, 0.0), |held| held.by);
                    let state = match (held, aimed) {
                        (Some(_), _) => " held",
                        (None, Some(_)) => " lit",
                        (None, None) => "",
                    };
                    rsx! {
                        div {
                            key: "{card.alt}",
                            class: "hand-slot{state}",
                            style: "--x: {card.shift}px; --r: {card.angle}deg; --rx: {rx}deg; --ry: {ry}deg; --dx: {dx}px; --dy: {dy}px; --sx: {sx}%; --sy: {sy}%;",
                            onpointerenter: move |event| {
                                let at = event.element_coordinates();
                                lit.set(Some(aim(i, (at.x, at.y), size_of(&event))));
                            },
                            onpointerdown: move |event| {
                                let client = event.client_coordinates();
                                let primary = event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary);
                                if let Some(next) = begin(pull(), event.pointer_id(), i, primary, (client.x, client.y)) {
                                    capture(&event);
                                    pull.set(Some(next));
                                }
                            },
                            onpointermove: move |event| {
                                let at = event.element_coordinates();
                                lit.set(Some(aim(i, (at.x, at.y), size_of(&event))));
                                if let Some(held) = pull() {
                                    let client = event.client_coordinates();
                                    pull.set(Some(follow(held, event.pointer_id(), (client.x, client.y))));
                                }
                            },
                            onpointerup: move |event| {
                                if pull().is_some_and(|held| held.pointer == event.pointer_id()) {
                                    pull.set(None);
                                    // Let go away from the card: no pointer is over it to leave.
                                    let at = event.element_coordinates();
                                    if !inside((at.x, at.y), size_of(&event)) {
                                        lit.set(None);
                                    }
                                }
                            },
                            onpointercancel: move |_| pull.set(None),
                            onlostpointercapture: move |_| pull.set(None),
                            onpointerleave: move |_| {
                                if pull().is_none() {
                                    lit.set(None);
                                }
                            },
                            div { class: "hand-card",
                                img {
                                    src: "{card.src}",
                                    alt: "{card.alt}",
                                    draggable: false,
                                }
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

    const CARD: (f64, f64) = (210.0, 293.0);

    #[test]
    fn a_pointer_at_the_middle_does_not_tilt() {
        assert_eq!(aim(0, (105.0, 146.5), CARD).tilt, (0.0, 0.0));
    }

    #[test]
    fn the_card_tips_toward_the_pointer_whatever_its_size() {
        let wide = aim(0, (210.0, 0.0), CARD);
        let narrow = aim(0, (150.0, 0.0), (150.0, 209.0));
        assert_eq!(wide.tilt, narrow.tilt, "the same edge asks the same tilt");
        assert!(wide.tilt.1 > 0.0 && wide.tilt.0 > 0.0);
        assert_eq!(wide.shine, (100.0, 0.0));
    }

    #[test]
    fn a_pointer_past_the_card_tilts_no_further() {
        assert_eq!(aim(0, (1050.0, -9.0), CARD), aim(0, (210.0, 0.0), CARD));
    }

    #[test]
    fn a_release_inside_the_card_keeps_it_lit() {
        assert!(inside((10.0, 20.0), CARD));
        assert!(!inside((-1.0, 20.0), CARD));
        assert!(!inside((10.0, 294.0), CARD));
    }

    #[test]
    fn only_the_primary_button_takes_hold() {
        assert!(begin(None, 1, 0, true, (3.0, 4.0)).is_some());
        assert!(
            begin(None, 1, 0, false, (3.0, 4.0)).is_none(),
            "right and middle clicks"
        );
    }

    #[test]
    fn a_second_pointer_neither_takes_nor_moves_a_held_card() {
        let held = begin(None, 1, 1, true, (10.0, 10.0));
        assert!(begin(held, 2, 0, true, (0.0, 0.0)).is_none());
        let held = held.expect("the first pointer holds");
        assert_eq!(follow(held, 2, (90.0, 90.0)), held);
        assert_eq!(follow(held, 1, (30.0, 5.0)).by, (20.0, -5.0));
    }
}
