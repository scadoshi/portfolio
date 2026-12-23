//! The Cairn page's demo: a made-up counter to press, with Cairn's own ring, figure and
//! celebration.

use dioxus::prelude::*;
use orangui::{Button, ButtonVariant};

use crate::components::cairn_celebration::{self, CelebrationLayers};
use crate::components::cairn_ring::{Ring, RingKey};

/// What a day asks for: few enough presses to get there.
const GOAL: u32 = 8;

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

/// The counter: its name, its goal, the ring with the figure beside it, and its buttons.
#[component]
pub(crate) fn CairnCounter() -> Element {
    let mut count = use_signal(|| 0_u32);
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
                Standing { count: now }
            }
            div { class: "cairn-progress",
                Ring { count: now, goal: GOAL }
                div { class: "cairn-figure",
                    span { class: "cairn-label",
                        RingKey { met: is_met }
                        "today"
                    }
                    span {
                        b { "{now}" }
                        span { class: "cairn-of", "/{GOAL}" }
                    }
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
            p { class: "cairn-note",
                "A made-up counter with Cairn's own ring and celebrations. Nothing is saved."
            }
        }
        CelebrationLayers { celebrations }
    }
}
