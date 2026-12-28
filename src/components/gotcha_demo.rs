//! The Gotcha page's demo: a locked desk that photographs whoever touches it. Three scenes play,
//! then the keyboard is the visitor's.

use std::iter;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::demo_motion::{self, Motion};
use crate::components::demo_player::{Panel, Place, Player};
use crate::components::layers::{Fading, Laid};
use crate::gotcha_demo::{self, Desk, Gotcha, INTERVAL, LINES, OPENING, Outcome, Touch, YOURS};

/// The rows of the drawn keyboard.
const ROWS: [&str; 4] = ["qwertyuiop", "asdfghjkl", "zxcvbnm", " "];
/// How many photos are on show: the newest ones.
const PHOTOS: usize = 4;
/// Where each touch leaves the mouse, in pixels from the middle of its pad.
const SPOTS: [(i8, i8); 5] = [(0, 0), (10, -12), (-9, 8), (8, 10), (-10, -9)];
/// How long a visitor's key stays down, in milliseconds.
const DOWN: u32 = 200;
/// How long the desk stays unlocked for the visitor, in milliseconds.
const UNLOCKED: u32 = 2600;

/// Hands the desk each key typed elsewhere in the demo or on the bare page while it is the
/// visitor's turn, ahead of the site's own shortcuts: "test" starts with the t that opens Themes.
/// A desk that is off the screen, an open sheet and a control outside the demo leave the key where
/// it was, and space still presses the button that has the focus.
const TYPED_JS: &str = r#"
if (!window.__gotchaTyped) {
    window.__gotchaTyped = true;
    window.addEventListener('keydown', (e) => {
        const desk = document.querySelector('.gotcha-yours .gotcha-desk');
        if (!desk || desk.contains(e.target) || e.key.length !== 1) return;
        if (e.ctrlKey || e.altKey || e.metaKey || e.isComposing) return;
        if (document.querySelector('.bottom-sheet.show, .alert-dialog[data-state="open"]')) return;
        const on = document.activeElement;
        if (on && on !== document.body && !on.closest('.demo')) return;
        if (e.key === ' ' && on && on.closest('button')) return;
        const { top, bottom } = desk.getBoundingClientRect();
        if (bottom <= 0 || top >= innerHeight) return;
        e.preventDefault();
        e.stopImmediatePropagation();
        const { key, code, shiftKey, repeat } = e;
        desk.dispatchEvent(new KeyboardEvent('keydown', { key, code, shiftKey, repeat, bubbles: true, cancelable: true }));
    }, true);
}
"#;

/// The visitor's turn at the desk.
#[derive(Clone, Debug, PartialEq)]
struct Turn {
    /// The visit to the scene it is from. A later visit starts over.
    visit: u32,
    desk: Desk,
    /// The page's time when the desk was locked.
    since: Duration,
    /// What the last touch came to.
    last: Option<Outcome>,
    /// What is down.
    down: Option<Touch>,
    /// Counts touches, so a timer that a later touch replaced knows to stop.
    touches: u32,
}

impl Turn {
    fn new(visit: u32) -> Self {
        Self {
            visit,
            desk: Desk::new(),
            since: demo_motion::clock(),
            last: None,
            down: None,
            touches: 0,
        }
    }
}

/// Touches the desk of this `visit`, lets go a moment later, and locks the desk again some time
/// after the secret.
fn touch(mut turn: Signal<Option<Turn>>, visit: u32, touched: Touch) {
    let now = turn.peek().clone().filter(|turn| turn.visit == visit);
    let mut now = now.unwrap_or_else(|| Turn::new(visit));
    if !now.desk.is_locked() {
        return;
    }
    let at = demo_motion::clock().saturating_sub(now.since);
    let outcome = now.desk.touch(touched, at);
    now.last = Some(outcome);
    now.down = Some(touched);
    now.touches = now.touches.wrapping_add(1);
    let count = now.touches;
    turn.set(Some(now));
    spawn(async move {
        let is_last = |turn: &Turn| turn.visit == visit && turn.touches == count;
        TimeoutFuture::new(DOWN).await;
        if let Some(turn) = turn.write().as_mut().filter(|turn| is_last(turn)) {
            turn.down = None;
        }
        if outcome != Outcome::Unlocked {
            return;
        }
        TimeoutFuture::new(UNLOCKED).await;
        if turn.peek().as_ref().is_some_and(is_last) {
            turn.set(None);
        }
    });
}

/// The touch a key on the visitor's own keyboard makes. Tab, the arrows and the like make none, so
/// they do on the page what they always do.
fn own_key(key: &Key) -> Option<Touch> {
    let Key::Character(text) = key else {
        return None;
    };
    let mut keys = text.chars();
    let key = keys.next()?;
    if keys.next().is_some() {
        return None;
    }
    Some(Touch::Key(key.to_lowercase().next().unwrap_or(key)))
}

/// Gives the drawn keyboard the focus, without scrolling the page to it, when the demo has it
/// already: the visitor's press opened the scene.
#[cfg(target_arch = "wasm32")]
fn take_focus(desk: &MountedData) {
    use web_sys::wasm_bindgen::JsCast;
    use web_sys::{Element, FocusOptions, HtmlElement};

    let Some(desk) = desk.downcast::<Element>() else {
        return;
    };
    let active = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element());
    let is_here = active
        .and_then(|active| active.closest(".demo").ok()?)
        .is_some();
    if !is_here {
        return;
    }
    if let Some(desk) = desk.dyn_ref::<HtmlElement>() {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = desk.focus_with_options(&options);
    }
}

/// Without a browser nothing has the focus.
#[cfg(not(target_arch = "wasm32"))]
fn take_focus(_desk: &MountedData) {}

/// Someone at the desk, drawn. The four take turns.
#[component]
fn Person(photo: usize) -> Element {
    rsx! {
        svg { view_box: "0 0 120 90", "aria-hidden": "true",
            match photo % PHOTOS {
                0 => rsx! {
                    path { class: "gotcha-body", d: "M14 92c2-24 14-32 32-32s30 8 32 32" }
                    circle { class: "gotcha-body", cx: "46", cy: "36", r: "19" }
                    circle { class: "gotcha-dot", cx: "40", cy: "38", r: "2.4" }
                    circle { class: "gotcha-dot", cx: "53", cy: "38", r: "2.4" }
                    path { d: "M42 46h9M76 74c10-2 20 2 26 12" }
                },
                1 => rsx! {
                    path { class: "gotcha-body", d: "M32 92c2-22 12-30 30-30s28 8 30 30" }
                    circle { class: "gotcha-body", cx: "60", cy: "40", r: "19" }
                    circle { class: "gotcha-dot", cx: "54", cy: "45", r: "2.4" }
                    circle { class: "gotcha-dot", cx: "66", cy: "45", r: "2.4" }
                    path { d: "M57 52h6M34 80c-8 0-12 4-14 10M90 80c8 0 12 4 14 10" }
                },
                2 => rsx! {
                    path { class: "gotcha-body", d: "M40 92c2-22 12-30 30-30s28 8 30 30" }
                    g { transform: "rotate(-14 70 40)",
                        circle { class: "gotcha-body", cx: "70", cy: "38", r: "19" }
                        circle { class: "gotcha-dot", cx: "64", cy: "40", r: "2.4" }
                        circle { class: "gotcha-dot", cx: "77", cy: "40", r: "2.4" }
                        path { d: "M66 49q5-3 9 0" }
                    }
                    path { d: "M42 78L20 88M98 78l14 8" }
                },
                _ => rsx! {
                    path { class: "gotcha-body", d: "M22 92c2-16 14-24 38-24s36 8 38 24" }
                    circle { class: "gotcha-body", cx: "60", cy: "40", r: "25" }
                    circle { cx: "51", cy: "38", r: "5" }
                    circle { cx: "70", cy: "38", r: "5" }
                    circle { class: "gotcha-dot", cx: "51", cy: "38", r: "2" }
                    circle { class: "gotcha-dot", cx: "70", cy: "38", r: "2" }
                    circle { cx: "60", cy: "53", r: "4" }
                },
            }
        }
    }
}

/// The last four keys, each new one sliding in from the right.
#[component]
fn LastKeys(desk: Desk) -> Element {
    let presses = desk.keys();
    rsx! {
        div { class: "gotcha-last", class: if !desk.is_locked() { "demo-ok" },
            for (i, key) in desk.recent().into_iter().enumerate() {
                span { key: "{i}", class: "gotcha-slot",
                    for key in key {
                        // A space would leave its slot looking empty.
                        span { key: "{presses}", class: "gotcha-in",
                            if key == ' ' { "_" } else { "{key}" }
                        }
                    }
                }
            }
        }
    }
}

/// The part of the `meter` its bar fills on the page right now, from 0 to 1.
#[cfg(target_arch = "wasm32")]
fn filled(meter: &MountedData) -> Option<f64> {
    let meter = meter.downcast::<web_sys::Element>()?;
    let bar = meter.query_selector(".gotcha-left").ok()??;
    let whole = meter.get_bounding_client_rect().width();
    (whole > 0.0).then(|| bar.get_bounding_client_rect().width() / whole)
}

/// Without a browser no bar is drawn.
#[cfg(not(target_arch = "wasm32"))]
fn filled(_meter: &MountedData) -> Option<f64> {
    None
}

/// How long until the next photo: a bar that drains from the first of `left` to the second in
/// `lasts` milliseconds, and fills up first when `is_fresh`, for a new photo. Another `id` starts it
/// over, from where the bar stands.
#[component]
fn NextPhoto(id: String, is_locked: bool, is_fresh: bool, left: (f64, f64), lasts: u32) -> Element {
    let (from, to) = left;
    let is_ready = to <= 0.0;
    let bar = if is_locked { to } else { 0.0 };
    let mut meter = use_signal(|| None::<Rc<MountedData>>);
    // The page still has the last step's bar while this one renders.
    let stood = use_memo(use_reactive!(|id| {
        let _ = id;
        meter.peek().as_ref().and_then(|meter| filled(meter))
    }));
    let stood = stood().unwrap_or(bar);
    rsx! {
        div { class: "gotcha-meter", onmounted: move |event| meter.set(Some(event.data())),
            for id in iter::once(id) {
                div {
                    key: "{id}",
                    class: "gotcha-wait",
                    style: "--from: {stood:.3}; --to: {bar:.3}; --lasts: {lasts}ms",
                    div {
                        class: "gotcha-left",
                        class: if is_fresh { "gotcha-fills" } else if from > bar && is_locked { "gotcha-drains" },
                    }
                    if !is_locked {
                        span { "off" }
                    } else {
                        if !is_ready || from > 0.0 {
                            span {
                                class: if is_ready { "gotcha-soon" },
                                aria_hidden: is_ready.then_some("true"),
                                "in under a second"
                            }
                        }
                        if is_ready {
                            span { class: if from > 0.0 { "gotcha-ready" }, "ready" }
                        }
                    }
                }
            }
        }
    }
}

/// The newest photos in the folder, each named for when it was taken. `fresh` is the one the last
/// touch took.
#[component]
fn Photos(photos: Vec<Duration>, #[props(!optional)] fresh: Option<usize>) -> Element {
    let first = photos.len().saturating_sub(PHOTOS);
    let mut shown = photos.into_iter().enumerate().skip(first);
    rsx! {
        div { class: "gotcha-photos",
            for i in 0..PHOTOS {
                div { key: "{i}", class: "gotcha-photo",
                    for (photo, at) in shown.next() {
                        div { key: "{photo}", class: "gotcha-taken",
                            div {
                                class: "gotcha-shot",
                                class: if fresh == Some(photo) { "gotcha-flash" },
                                Person { photo }
                            }
                            div { class: "gotcha-name",
                                span { "{gotcha_demo::stamp(at).0}" }
                                span { "{gotcha_demo::stamp(at).1}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The desk at a place, beside the code behind it.
#[component]
fn Stage(place: Place<Gotcha>, visit: u32) -> Element {
    let motion = use_context::<Motion>();
    let is_yours = place.scene == YOURS;
    let turn = use_signal(|| None::<Turn>);
    let mut keyboard = use_signal(|| None::<Rc<MountedData>>);
    use_effect(use_reactive!(|(is_yours, visit)| {
        // Another visit takes the focus again.
        let _ = visit;
        if let Some(keyboard) = keyboard.peek().as_ref().filter(|_| is_yours) {
            take_focus(keyboard);
        }
    }));
    let Some(step) = Gotcha::step(place.scene, place.step) else {
        return rsx! {};
    };

    let yours = turn().filter(|turn| is_yours && turn.visit == visit);
    let (desk, shot, down, words, at, left, lasts);
    if is_yours {
        let last = yours.as_ref().and_then(|turn| turn.last);
        (words, at) = last.map_or(OPENING, Outcome::told);
        shot = last == Some(Outcome::Shot);
        down = yours.as_ref().and_then(|turn| turn.down);
        desk = yours.map_or_else(Desk::new, |turn| turn.desk);
        // The bar of a photo runs on through the touches it turns away.
        left = (if desk.photos().is_empty() { 0.0 } else { 1.0 }, 0.0);
        lasts = u32::try_from(INTERVAL.as_millis()).unwrap_or(u32::MAX);
    } else {
        let played = Gotcha::played(place.scene, place.step);
        (words, at) = (step.words, step.at);
        (desk, shot, left) = (played.desk, played.shot, played.left);
        down = step.touch;
        lasts = step.moving();
    }
    let taken = desk.photos().len();
    let bar = if is_yours {
        format!("{visit}-{taken}")
    } else {
        format!("{visit}-{}-{}", place.scene, place.step)
    };
    let is_locked = desk.is_locked();
    let is_fresh = if is_yours { taken > 0 } else { shot };
    let is_live = (motion.live)() && !(motion.rewound)();
    let spot = desk.moves().checked_rem(SPOTS.len()).unwrap_or_default();
    let (x, y) = SPOTS.get(spot).copied().unwrap_or_default();
    let press = move |touched| {
        touch(turn, visit, touched);
        // The keys take no focus of their own, so the visitor's keyboard goes on working.
        if let Some(keyboard) = keyboard.peek().as_ref() {
            take_focus(keyboard);
        }
    };

    rsx! {
        Panel { code: at.code, line: at.line(), lines: LINES, tall: None }
        div {
            class: "demo-state gotcha",
            class: if is_live { "gotcha-live" },
            class: if is_yours { "gotcha-yours" },
            class: if !is_locked { "gotcha-free" },
            p { class: "demo-says demo-laid",
                Laid { texts: Gotcha::words(), now: words }
            }
            p { class: "gotcha-label",
                Fading {
                    text: if is_locked { "Locked: keyboard and mouse" } else { "Unlocked: keyboard and mouse" },
                }
            }
            div {
                class: "gotcha-desk",
                role: "group",
                aria_label: "Keyboard and mouse",
                tabindex: if is_yours { "0" } else { "-1" },
                onmounted: move |event| keyboard.set(Some(event.data())),
                onkeydown: move |event| {
                    let with = event.modifiers();
                    if !is_yours || !(with - Modifiers::SHIFT).is_empty() {
                        return;
                    }
                    let Some(touched) = own_key(&event.key()) else {
                        return;
                    };
                    // Space scrolls the page, and a slash or a quote opens Firefox's search.
                    event.prevent_default();
                    if !event.is_auto_repeating() {
                        touch(turn, visit, touched);
                    }
                },
                div { class: "gotcha-keys",
                    for row in ROWS {
                        div { key: "{row}", class: "gotcha-row",
                            for key in row.chars() {
                                button {
                                    key: "{key}",
                                    class: "gotcha-key",
                                    class: if down == Some(Touch::Key(key)) { "gotcha-down" },
                                    r#type: "button",
                                    tabindex: "-1",
                                    disabled: !is_yours,
                                    aria_label: if key == ' ' { "space" },
                                    onclick: move |_| press(Touch::Key(key)),
                                    "{key}"
                                }
                            }
                        }
                    }
                }
                div { class: "gotcha-pad",
                    button {
                        class: "gotcha-mouse",
                        class: if down == Some(Touch::Mouse) { "gotcha-down" },
                        r#type: "button",
                        tabindex: "-1",
                        disabled: !is_yours,
                        aria_label: "mouse",
                        style: "transform: translate({x}px, {y}px)",
                        onclick: move |_| press(Touch::Mouse),
                    }
                }
            }
            div { class: "gotcha-rules",
                div {
                    p { class: "gotcha-label", "Last four keys" }
                    LastKeys { desk: desk.clone() }
                }
                div {
                    p { class: "gotcha-label", "Next photo" }
                    NextPhoto { id: bar, is_locked, is_fresh, left, lasts }
                }
            }
            p { class: "gotcha-label", "gotchas/" }
            Photos {
                photos: desk.photos().to_vec(),
                fresh: taken.checked_sub(1).filter(|_| shot),
            }
        }
    }
}

/// The desk Gotcha locks: a touch, a burst of keys and the secret, then the visitor's turn.
#[component]
pub(crate) fn GotchaDemo() -> Element {
    use_effect(|| {
        document::eval(TYPED_JS);
    });
    let state = use_callback(move |(place, visit): (Place<Gotcha>, u32)| {
        rsx! {
            Stage { place, visit }
        }
    });
    rsx! {
        Player::<Gotcha> { title: "Caught at the keyboard", state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Gotcha>();
    }

    #[test]
    fn every_key_of_the_visitor_s_that_types_counts() {
        let typed = |text: &str| own_key(&Key::Character(text.to_string()));
        assert_eq!(typed("t"), Some(Touch::Key('t')));
        assert_eq!(typed("T"), Some(Touch::Key('t')));
        assert_eq!(typed(" "), Some(Touch::Key(' ')));
        assert_eq!(typed("/"), Some(Touch::Key('/')));
    }

    #[test]
    fn keys_that_move_about_the_page_are_left_alone() {
        for key in [
            Key::Tab,
            Key::ArrowLeft,
            Key::ArrowDown,
            Key::Enter,
            Key::Escape,
        ] {
            assert_eq!(own_key(&key), None, "{key:?}");
        }
    }
}
