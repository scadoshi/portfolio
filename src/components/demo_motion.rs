//! What moves in the demos: bytes that pour in, dock and fall away, parts that fly, and a
//! count that runs.
//!
//! Everything but the count is a CSS animation on an element that a step puts on the page. A pause
//! can stop it halfway, it ends as the plain element, and a step that leaves the element alone
//! never cuts it short.

use dioxus::core::Task;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::DockIcon;

/// When a read's bytes start to land in the buffer, in milliseconds after its packet sets off.
const POUR: usize = 340;
/// How long after the first byte the last one starts to land, in milliseconds.
const SPREAD: usize = 420;
/// How long a frame of the count shows, in milliseconds.
const TICK: u32 = 30;
/// How many frames the count runs for, about as long as the bytes pour.
const TICKS: usize = 18;

/// What the demo's moving parts need to know about it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    /// Whether anything was pressed yet. Until then the page is a still.
    pub live: Signal<bool>,
    /// Whether a pause holds every motion where it is.
    pub held: Signal<bool>,
    /// Whether the last press stepped back, to a step that eases in with its motion already done.
    pub rewound: Signal<bool>,
}

/// Whether the element this is called for came onto the page after the first press, on the way
/// forward. It keeps the answer, so what was there before never starts to move.
pub(crate) fn use_moves() -> bool {
    let motion = use_context::<Motion>();
    use_hook(|| *motion.live.peek() && !*motion.rewound.peek())
}

/// How characters come to be where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entrance {
    /// They pour in one after another, left to right.
    Pour,
    /// They came with the block they are in.
    Still,
    /// They were here, and fall away.
    Fall,
}

/// A run of the buffer's characters, each in a box of its own that can move. `first` is the index
/// of the first one in the buffer's `total`, and `bad` the one the parser stopped at.
#[component]
pub(crate) fn Characters(
    text: String,
    first: usize,
    total: usize,
    entrance: Entrance,
    bad: Option<usize>,
) -> Element {
    let moves = use_moves();
    let class = match entrance {
        Entrance::Pour if moves => "demo-char demo-pour",
        Entrance::Pour | Entrance::Still => "demo-char",
        Entrance::Fall => "demo-char demo-fall",
    };
    rsx! {
        for (i, character) in text.chars().enumerate() {
            Character {
                key: "{i}",
                class,
                character,
                at: first.saturating_add(i),
                style: style(entrance, first.saturating_add(i), total),
                bad: bad == Some(first.saturating_add(i)),
            }
        }
    }
}

/// When character `at` of `total` starts to move, and how far it turns as it falls. Falling ones
/// leave out of order, so the row crumbles.
fn style(entrance: Entrance, at: usize, total: usize) -> String {
    match entrance {
        Entrance::Still => String::new(),
        Entrance::Pour => {
            let after = at.saturating_mul(SPREAD).checked_div(total);
            let wait = after.unwrap_or_default().saturating_add(POUR);
            format!("--demo-wait: {wait}ms")
        }
        Entrance::Fall => {
            // Squares scatter where a plain multiple would make a wave.
            let scatter = at.wrapping_mul(at).wrapping_mul(7).wrapping_add(at);
            let wait = (scatter % 17).saturating_mul(14);
            let turn = (scatter % 9).saturating_mul(20);
            format!("--demo-wait: {wait}ms; --demo-turn: {turn}deg")
        }
    }
}

/// One character of the buffer.
#[component]
fn Character(class: &'static str, character: char, at: usize, style: String, bad: bool) -> Element {
    rsx! {
        span {
            class: "{class}",
            class: if bad { "demo-bad" },
            style,
            "data-at": "{at}",
            "data-char": if bad { "{character}" },
            "{character}"
        }
    }
}

/// Something that flies in from where `source` (a selector inside the demo's state) stands. It
/// sets off as `face`, the way it looked there, and turns into `label` on the way. A step back
/// has it landed already.
#[component]
pub(crate) fn Flight(
    source: String,
    face: String,
    label: String,
    class: &'static str,
    #[props(default)] face_class: &'static str,
    #[props(default)] wait: u32,
) -> Element {
    let moves = use_moves();
    rsx! {
        span {
            class: "{class} demo-flight",
            class: if !moves { "demo-landed" },
            onmounted: move |event| {
                if moves {
                    aim(&event, &source, wait);
                }
            },
            span { class: "demo-face {face_class}", aria_hidden: "true", "{face}" }
            span { class: "demo-label-in", "{label}" }
        }
    }
}

/// Starts a flight with its face, or all of it when it has none, exactly over its source.
#[cfg(target_arch = "wasm32")]
pub(crate) fn aim(event: &MountedEvent, source: &str, wait: u32) {
    use dioxus::web::WebEventExt;

    let Some(flight) = event.try_as_web_event() else {
        return;
    };
    let find = || {
        let face = flight.query_selector(".demo-face").ok()?;
        let face = face.unwrap_or_else(|| flight.clone());
        let state = flight.closest(".demo-state").ok()??;
        let from = state.query_selector(source).ok()??;
        Some((
            from.get_bounding_client_rect(),
            face.get_bounding_client_rect(),
        ))
    };
    // With no source on the page it turns into its label where it is.
    let (x, y) = find().map_or((0.0, 0.0), |(from, face)| {
        (
            from.left() - face.left(),
            f64::midpoint(from.top(), from.bottom()) - f64::midpoint(face.top(), face.bottom()),
        )
    });
    // A refused style only means it doesn't fly.
    let _ = flight.set_attribute(
        "style",
        &format!("--demo-x: {x}px; --demo-y: {y}px; --demo-wait: {wait}ms"),
    );
}

/// Without a browser nothing flies.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn aim(_event: &MountedEvent, _source: &str, _wait: u32) {}

/// Whether the visitor asked for no motion.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_reduced() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()?
        })
        .is_some_and(|query| query.matches())
}

/// Without a browser there is no one to ask.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn is_reduced() -> bool {
    false
}

/// A change in the count: from what, to what, and a number no other change has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    pub from: usize,
    pub to: usize,
    pub id: (u32, usize, bool),
}

/// The count on frame `tick` of [`TICKS`].
fn count_at(Change { from, to, .. }: Change, tick: usize) -> usize {
    let moved = from
        .abs_diff(to)
        .saturating_mul(tick.min(TICKS))
        .checked_div(TICKS)
        .unwrap_or_default();
    if to > from {
        from.saturating_add(moved)
    } else {
        from.saturating_sub(moved)
    }
}

/// The count to show for `change`: its end at first and on a step back, and otherwise every number
/// on the way there.
pub(crate) fn use_count(change: Change) -> usize {
    let motion = use_context::<Motion>();
    let mut shown = use_signal(|| change.to);
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|change| {
        if let Some(task) = running.take() {
            task.cancel();
        }
        let is_still = !*motion.live.peek() || *motion.rewound.peek() || is_reduced();
        if is_still || change.from == change.to {
            shown.set(change.to);
            return;
        }
        shown.set(change.from);
        running.set(Some(spawn(async move {
            // Bytes that arrive have to get here first.
            let wait = if change.to > change.from { POUR } else { 0 };
            let first = wait.checked_div(usize::try_from(TICK).unwrap_or(1));
            let mut ahead = first.unwrap_or_default();
            let mut tick = 0;
            while tick < TICKS {
                TimeoutFuture::new(TICK).await;
                if *motion.held.peek() {
                    continue;
                }
                if ahead > 0 {
                    ahead = ahead.saturating_sub(1);
                    continue;
                }
                tick = tick.saturating_add(1);
                shown.set(count_at(change, tick));
            }
        })));
    }));
    shown()
}

/// An arrow beside a label, which nudges the way it points once when it comes onto the page.
#[component]
pub(crate) fn Nudge(path: &'static str) -> Element {
    let moves = use_moves();
    rsx! {
        span { class: "demo-into", class: if moves { "demo-nudge" },
            DockIcon { path }
        }
    }
}

/// A count of bytes: "1 byte", "1,024 bytes".
pub(crate) fn byte_count(count: usize) -> String {
    let unit = if count == 1 { "byte" } else { "bytes" };
    let count = orangui::with_separators(u64::try_from(count).unwrap_or(u64::MAX));
    format!("{count} {unit}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_starts_and_ends_on_its_numbers_and_never_turns_back() {
        for (from, to) in [(0, 36), (0, 1024), (2048, 3072), (1024, 0), (7, 7)] {
            let change = Change {
                from,
                to,
                id: (0, 0, false),
            };
            let counts: Vec<usize> = (0..=TICKS).map(|tick| count_at(change, tick)).collect();
            assert_eq!(counts.first(), Some(&from));
            assert_eq!(counts.last(), Some(&to));
            assert!(
                counts.is_sorted() || counts.iter().rev().is_sorted(),
                "{counts:?}"
            );
        }
    }
}
