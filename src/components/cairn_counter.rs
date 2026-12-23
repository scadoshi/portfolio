//! The Cairn page's demo: a made-up counter to press, with Cairn's own rings, figures and
//! celebrations.

use dioxus::prelude::*;
use orangui::{Button, ButtonVariant, Chip};

use crate::components::cairn_celebration::{self, CelebrationLayers};
use crate::components::cairn_ring::{Period, Ring, RingKey, RingShape, Rings};

/// What a day asks for: few enough presses to get there.
const GOAL: u32 = 8;
/// What a month of 30 days asks for.
const MONTH_GOAL: u32 = GOAL * 30;
/// What a year of 365 days asks for.
const YEAR_GOAL: u32 = GOAL * 365;

/// Logged this month before today, the 18th: a little over the goal.
///
/// A day's presses never add a digit to this or the totals below, so nothing beside them moves.
const MONTH_BEFORE: u32 = 139;
/// Logged this year before today, September 18: far enough along that the year is never behind.
const YEAR_BEFORE: u32 = 2_104;
/// Logged before today since the counter was made, last year.
const LIFETIME_BEFORE: u32 = 3_412;

/// The rings with `count` logged today, innermost first.
fn rings(count: u32) -> [Ring; 3] {
    [
        (Period::Day, 0, GOAL),
        (Period::Month, MONTH_BEFORE, MONTH_GOAL),
        (Period::Year, YEAR_BEFORE, YEAR_GOAL),
    ]
    .map(|(period, before, goal)| Ring {
        period,
        count: count.saturating_add(before),
        goal,
    })
}

/// `count` with its thousands apart: "2,104".
fn thousands(count: u32) -> String {
    orangui::with_separators(u64::from(count))
}

/// What is left of the goal, as Cairn's chip says it.
#[component]
fn Standing(count: u32) -> Element {
    let left = GOAL.saturating_sub(count);
    rsx! {
        if left > 0 {
            span { class: "stat-chip cairn-to-go", "{left} to go" }
        } else {
            span { class: "stat-chip stat-chip-success", "goal met" }
        }
    }
}

/// The figures beside the rings, two by two: each ring's count over what it was asked for, then
/// the lifetime count.
#[component]
fn Figures(rings: [Ring; 3], lifetime: u32, shape: RingShape) -> Element {
    rsx! {
        div { class: "cairn-figures",
            for ring in rings {
                div { key: "{ring.period.label()}", class: "cairn-figure",
                    span { class: "cairn-label",
                        RingKey { ring, shape }
                        "{ring.period.label()}"
                    }
                    span {
                        b { {thousands(ring.count)} }
                        span { class: "cairn-of", "/{thousands(ring.goal)}" }
                    }
                }
            }
            div { class: "cairn-figure",
                span { class: "cairn-label", "lifetime" }
                b { {thousands(lifetime)} }
            }
        }
    }
}

/// The ring shapes, each a button, the one in use lit.
#[component]
fn ShapeChoice(shape: Signal<RingShape>, ready: bool) -> Element {
    rsx! {
        div { class: "cairn-shape", role: "group", "aria-labelledby": "counter-shape",
            span { id: "counter-shape", class: "cairn-shape-label", "Ring shape" }
            div { class: "cairn-shapes",
                for option in RingShape::ALL {
                    Chip {
                        key: "{option.label()}",
                        selected: option == shape(),
                        toggle: true,
                        // The kit draws a disabled chip as not selected.
                        disabled: !ready && option != shape(),
                        onclick: move |_| {
                            let mut shape = shape;
                            shape.set(option);
                        },
                        "{option.label()}"
                    }
                }
            }
        }
    }
}

/// The counter: its name, its goal, the rings with the figures beside them, its buttons, and the
/// choice of ring shape.
#[component]
pub(crate) fn CairnCounter() -> Element {
    let mut count = use_signal(|| 0_u32);
    let shape = use_signal(|| RingShape::Squircle);
    let celebrations = cairn_celebration::use_celebrations();
    // The page arrives before the code that answers a press.
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));

    let now = count();
    let is_met = now >= GOAL;
    rsx! {
        section { class: "cairn-counter", "aria-labelledby": "counter-title",
            h2 { id: "counter-title", "Glasses of water" }
            div { class: "cairn-chips", role: "status",
                span { class: "stat-chip stat-chip-info", "{GOAL}/day" }
                span { class: "stat-chip stat-chip-info", "{thousands(YEAR_GOAL)}/year" }
                Standing { count: now }
            }
            div { class: "cairn-progress",
                Rings { rings: rings(now), shape: shape() }
                Figures {
                    rings: rings(now),
                    lifetime: LIFETIME_BEFORE.saturating_add(now),
                    shape: shape(),
                }
            }
            div { class: "cairn-steps",
                Button {
                    variant: ButtonVariant::Action,
                    disabled: !ready() || now == 0,
                    onclick: move |_| count.set(count().saturating_sub(1)),
                    "-1"
                }
                Button {
                    variant: ButtonVariant::Action,
                    disabled: !ready() || is_met,
                    onclick: move |_| {
                        let next = count().saturating_add(1);
                        // Two presses can land before the button is off.
                        if next > GOAL {
                            return;
                        }
                        count.set(next);
                        if next == GOAL {
                            celebrations.celebrate();
                        }
                    },
                    "+1"
                }
                Button {
                    variant: ButtonVariant::Action,
                    disabled: !ready() || now == 0,
                    onclick: move |_| count.set(0),
                    "Start over"
                }
            }
            ShapeChoice { shape, ready: ready() }
            p { class: "cairn-note",
                "A made-up counter with Cairn's own rings and celebrations. Nothing is saved."
            }
        }
        CelebrationLayers { celebrations }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_days_presses_move_every_ring_and_never_add_a_digit() {
        let (start, end) = (rings(0), rings(GOAL));
        for (before, after) in start.iter().zip(&end).skip(1) {
            assert_eq!(after.count, before.count + GOAL, "{:?}", before.period);
            assert_eq!(
                thousands(after.count).len(),
                thousands(before.count).len(),
                "{:?}",
                before.period
            );
            assert!(after.count < after.goal, "{:?}", before.period);
        }
        assert_eq!(
            thousands(LIFETIME_BEFORE).len(),
            thousands(LIFETIME_BEFORE + GOAL).len()
        );
    }

    #[test]
    fn the_year_is_never_behind_and_holds_the_month() {
        const {
            // September 18 is the 261st day of the year.
            assert!(YEAR_BEFORE >= GOAL * 261);
            assert!(MONTH_BEFORE >= GOAL * 17);
            assert!(MONTH_BEFORE < YEAR_BEFORE && YEAR_BEFORE < LIFETIME_BEFORE);
        }
    }
}
