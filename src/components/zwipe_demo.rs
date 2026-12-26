//! The Zwipe page's demo: a pile of cards that a played finger or the visitor's own throws, the
//! numbers the app's rule reads off the drag, and the rule as it runs.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::code_block;
use crate::components::demo_motion::{self, Motion, Picture};
use crate::components::demo_player::{self, Place, Player};
use crate::components::layers::{Fading, Layer};
use crate::zwipe::flight::{Pose, Room};
use crate::zwipe::hand::{self, Swipe};
use crate::zwipe_demo::{
    self, CODE, Card, Moment, Ran, Reading, Run, Sight, Stage, Turn, YOURS, Zwipe,
};

/// How often a card on the move is drawn, in milliseconds.
const FRAME: u32 = 16;
/// A touch this near the window's left edge is the phone's own back swipe, in pixels.
const EDGE: f64 = 24.0;
/// The cards that go round, each with its name.
const FACES: [(Asset, &str); 4] = [
    (
        asset!("/assets/cards/satya.jpg"),
        "Satya, Aetherflux Genius",
    ),
    (
        asset!("/assets/cards/isshin328.jpg"),
        "Isshin, Two Heavens as One",
    ),
    (
        asset!("/assets/cards/shorikai.jpg"),
        "Shorikai, Genesis Engine",
    ),
    (asset!("/assets/cards/themb-slx.jpg"), "Themberchaud"),
];
/// The four sectors of the ring, as the rule cuts it: 35 degrees either side of each axis.
const SECTORS: [(Swipe, &str); 4] = [
    (
        Swipe::Right,
        "M83.59 76.52L105.87 92.12A56 56 0 0 0 105.87 27.88L83.59 43.48A28.8 28.8 0 0 1 83.59 76.52Z",
    ),
    (
        Swipe::Up,
        "M76.52 36.41L92.12 14.13A56 56 0 0 0 27.88 14.13L43.48 36.41A28.8 28.8 0 0 1 76.52 36.41Z",
    ),
    (
        Swipe::Left,
        "M36.41 43.48L14.13 27.88A56 56 0 0 0 14.13 92.12L36.41 76.52A28.8 28.8 0 0 1 36.41 43.48Z",
    ),
    (
        Swipe::Down,
        "M43.48 83.59L27.88 105.87A56 56 0 0 0 92.12 105.87L76.52 83.59A28.8 28.8 0 0 1 43.48 83.59Z",
    ),
];

/// Where the cards rest before the page has been measured.
const UNMEASURED: Room = Room {
    left: 0.0,
    top: 0.0,
    width: 190.0,
    height: 265.0,
    window: (1440.0, 900.0),
};

/// Where the pile is in the window.
#[cfg(target_arch = "wasm32")]
fn measure(pile: &MountedData) -> Option<Room> {
    let bounds = pile
        .downcast::<web_sys::Element>()?
        .get_bounding_client_rect();
    let window = web_sys::window()?;
    Some(Room {
        left: bounds.x(),
        top: bounds.y(),
        width: bounds.width(),
        height: bounds.height(),
        window: (
            window.inner_width().ok()?.as_f64()?,
            window.inner_height().ok()?.as_f64()?,
        ),
    })
}

/// Without a browser there is nothing to measure.
#[cfg(not(target_arch = "wasm32"))]
fn measure(_pile: &MountedData) -> Option<Room> {
    None
}

/// Has the pile keep the pointer, so a drag goes on past the card and the window's edge.
#[cfg(target_arch = "wasm32")]
fn capture(pile: &MountedData, pointer: i32) {
    if let Some(pile) = pile.downcast::<web_sys::Element>() {
        // A refused capture only means the drag stops at the pile's edge.
        let _ = pile.set_pointer_capture(pointer);
    }
}

/// Without a browser there is no pointer to keep.
#[cfg(not(target_arch = "wasm32"))]
fn capture(_pile: &MountedData, _pointer: i32) {}

/// Puts each card that is off the pile, and the finger, in the browser's top layer, over the header
/// and everything else, and takes the ones that are home out of it. The last one put there is on
/// top, so a card that Undo brings back while it still flies off is put there again, over the
/// dragged one.
#[cfg(target_arch = "wasm32")]
fn raise(pile: &MountedData) {
    use web_sys::HtmlElement;
    use web_sys::wasm_bindgen::JsCast;

    /// Marks a card that was in the air at the last draw.
    const FLOWN: &str = "data-flown";

    let Some(pile) = pile.downcast::<web_sys::Element>() else {
        return;
    };
    let mut next = pile.first_element_child();
    while let Some(child) = next {
        next = child.next_element_sibling();
        let is_up = child.has_attribute("data-up");
        if child.class_list().contains("zwipe-thrown") {
            let _ = child.set_attribute(FLOWN, "");
        } else if child.has_attribute(FLOWN) {
            let _ = child.remove_attribute(FLOWN);
            let _ = child.remove_attribute("popover");
        }
        if is_up == child.has_attribute("popover") {
            continue;
        }
        // A browser without a top layer leaves the card where it is, over the rest of the page.
        if !is_up {
            let _ = child.remove_attribute("popover");
        } else if let Some(child) = child.dyn_ref::<HtmlElement>() {
            let _ = child.set_attribute("popover", "manual");
            let _ = child.show_popover();
        }
    }
}

/// Without a browser there is no top layer.
#[cfg(not(target_arch = "wasm32"))]
fn raise(_pile: &MountedData) {}

/// Presses the player's "Your turn", which stops the play: the visitor has a card in hand.
#[cfg(target_arch = "wasm32")]
fn open_yours(pile: &MountedData) {
    use web_sys::HtmlElement;
    use web_sys::wasm_bindgen::JsCast;

    let last = pile
        .downcast::<web_sys::Element>()
        .and_then(|pile| pile.closest(".demo").ok()?)
        .and_then(|demo| demo.query_selector(".demo-scenes button:last-child").ok()?);
    if let Some(button) = last.and_then(|last| last.dyn_into::<HtmlElement>().ok()) {
        button.click();
    }
}

/// Without a browser there is no button to press.
#[cfg(not(target_arch = "wasm32"))]
fn open_yours(_pile: &MountedData) {}

/// The time on the page's clock, in milliseconds.
fn now() -> f64 {
    demo_motion::clock().as_secs_f64() * 1000.0
}

/// When `event` happened and when the page got to it.
fn moment(event: &PointerEvent) -> Moment {
    let heard = now();
    Moment {
        happened: stamp(event).unwrap_or(heard),
        heard,
    }
}

/// The event's own time, which the browser gives on the page's clock.
#[cfg(target_arch = "wasm32")]
fn stamp(event: &PointerEvent) -> Option<f64> {
    use dioxus::web::WebEventExt;

    Some(event.try_as_web_event()?.time_stamp())
}

/// Without a browser an event has no time.
#[cfg(not(target_arch = "wasm32"))]
fn stamp(_event: &PointerEvent) -> Option<f64> {
    None
}

/// A picture's time on the timeline, in milliseconds. The step a time ends falls on is told apart
/// from the next, so what the seconds lost is rounded off.
fn time_of(picture: Picture) -> f64 {
    (picture.time * 1_000_000.0).round() / 1000.0
}

/// Whose picture is on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hand {
    /// The timeline's.
    Played,
    /// The visitor's, who took a card off a played scene. The player has yet to follow.
    Taking,
    /// The visitor's, from the moment the card was taken.
    Taken,
}

/// The finger that holds a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Finger {
    id: i32,
    is_mouse: bool,
}

/// One picture of the demo: the one on show, or one fading out under it.
struct Shown {
    /// Its cards' keys start with this. A card taken off a played scene keeps the element it has.
    id: u32,
    layer: Layer<()>,
    /// The style that fades it.
    fade: String,
    sight: Sight,
}

/// The style of a card's place. One that is up is placed in the window, where the pile is. Each names
/// the same properties, since Dioxus keeps the ones a new style leaves out.
fn place_of(pose: Pose, is_up: bool, room: Room) -> String {
    let Pose { x, y, turn } = pose;
    let place = format!("translate: {x:.1}px {y:.1}px; rotate: {turn:.2}deg");
    if !is_up {
        return format!("{place}; left: 0; top: 0; width: 100%; height: 100%");
    }
    let Room {
        left,
        top,
        width,
        height,
        ..
    } = room;
    format!(
        "{place}; left: {left:.2}px; top: {top:.2}px; width: {width:.2}px; height: {height:.2}px"
    )
}

/// A card of the pile. `onpress` takes the press that may start a drag. One that is thrown lets a
/// press through to the pile.
#[component]
fn Face(
    card: Card,
    is_thrown: bool,
    room: Room,
    fade: String,
    onpress: EventHandler<PointerEvent>,
) -> Element {
    let face = card.number.checked_rem(FACES.len()).unwrap_or_default();
    let Some((image, name)) = FACES.get(face) else {
        return rsx! {};
    };
    let depth = card.depth;
    let place = place_of(card.pose, card.is_up, room);
    rsx! {
        div {
            class: "zwipe-card",
            class: if is_thrown {
                "zwipe-thrown"
            } else if depth < 0.5 {
                "zwipe-top"
            },
            "data-up": card.is_up.then_some(""),
            style: "{place}; {fade}",
            onpointerdown: move |event| onpress.call(event),
            div {
                class: "zwipe-face",
                style: "transform: translateY({depth * 7.0:.2}px) scale({1.0 - depth * 0.045:.4}); opacity: {card.opacity:.3}",
                img { src: *image, alt: *name, draggable: "false" }
            }
        }
    }
}

/// A bar in pieces that fill one after the other. `ends` are their ends, the last one the bar's.
#[component]
fn Bar(value: f64, ends: Vec<f64>) -> Element {
    let mut start = 0.0;
    let mut pieces = Vec::new();
    for end in ends {
        let length = end - start;
        pieces.push((length, ((value - start) / length).clamp(0.0, 1.0)));
        start = end;
    }
    rsx! {
        div { class: "zwipe-bar",
            for (i, (length, full)) in pieces.into_iter().enumerate() {
                span { key: "{i}", style: "flex-grow: {length}",
                    span { style: "transform: scaleX({full:.3})" }
                }
            }
        }
    }
}

/// The numbers the rule goes by: how far, how fast and which way.
#[component]
fn Meters(reading: Option<Reading>) -> Element {
    /// The two distances the rule asks for and where the bar ends, in pixels.
    const DISTANCES: [f64; 3] = [36.0, 90.0, 120.0];
    /// A flick's slowest speed and where the bar ends, in pixels per second.
    const SPEEDS: [f64; 2] = [800.0, 1200.0];
    let distance = reading.map_or(0.0, |reading| reading.distance);
    let speed = reading.map_or(0.0, |reading| reading.speed);
    let is_far = reading.is_some_and(|reading| reading.is_far());
    let is_flick = reading.is_some_and(|reading| reading.is_flick);
    let angle = reading.and_then(|reading| reading.angle());
    let way = reading.and_then(|reading| reading.way);
    let degrees = reading.and_then(|reading| reading.degrees);
    rsx! {
        div { class: "zwipe-meters", class: if reading.is_none() { "zwipe-idle" },
            div { class: "zwipe-meter", class: if is_far { "zwipe-met" },
                p { span { "Distance" } b { "{distance.floor()}px" } }
                Bar { value: distance, ends: DISTANCES.to_vec() }
                p { class: "zwipe-marks",
                    span { style: "left: 30%", "36" }
                    span { style: "left: 75%", "90" }
                }
            }
            div { class: "zwipe-meter", class: if is_flick { "zwipe-met" },
                p { span { "Speed" } b { "{speed.floor()}px/s" } }
                Bar { value: speed, ends: SPEEDS.to_vec() }
                p { class: "zwipe-marks", span { style: "left: 66.667%", "800" } }
            }
            div { class: "zwipe-angle",
                p {
                    span { "Angle" }
                    b { {angle.unwrap_or_default()} }
                }
                svg { view_box: "0 0 120 120", "aria-hidden": "true",
                    circle { class: "zwipe-ring", cx: "60", cy: "60", r: "42.4" }
                    for (sector, path) in SECTORS {
                        path {
                            key: "{path}",
                            class: "zwipe-sector",
                            class: if way == Some(sector) { "zwipe-lit" },
                            d: path,
                        }
                    }
                    circle { class: "zwipe-edge", cx: "60", cy: "60", r: "56" }
                    circle { class: "zwipe-edge", cx: "60", cy: "60", r: "28.8" }
                    path {
                        class: "zwipe-line",
                        class: if degrees.is_some() { "zwipe-lit" },
                        d: "M60 60H83",
                        style: "transform: rotate({-degrees.unwrap_or_default():.1}deg)",
                    }
                }
            }
        }
    }
}

/// How often each swipe counted, the last one lit.
#[component]
fn Counts(log: Vec<Swipe>) -> Element {
    let counts = [
        (Swipe::Left, "Left"),
        (Swipe::Right, "Right"),
        (Swipe::Up, "Up"),
        (Swipe::Down, "Undo"),
    ]
    .map(|(way, name)| (way, name, log.iter().filter(|swipe| **swipe == way).count()));
    rsx! {
        p { class: "zwipe-counts",
            for (way, name, count) in counts {
                span {
                    key: "{name}",
                    class: if log.last() == Some(&way) { "zwipe-lit" },
                    "{name} "
                    b { "{count}" }
                }
            }
        }
    }
}

/// What a line holds as it runs. It keeps its last words while it fades out.
#[component]
fn Value(text: Option<String>) -> Element {
    let mut last = use_hook(|| CopyValue::new(String::new()));
    let is_on = text.is_some();
    if let Some(text) = text {
        last.set(text);
    }
    let words = last.read().clone();
    rsx! {
        if !words.is_empty() {
            b { class: "zwipe-value", class: if is_on { "zwipe-on" }, aria_hidden: !is_on, "{words}" }
        }
    }
}

/// A line of the app's code and what it holds as it runs.
#[component]
fn Line(
    html: Option<&'static str>,
    plain: &'static str,
    is_lit: bool,
    value: Option<String>,
) -> Element {
    rsx! {
        span { class: "demo-line", class: if is_lit { "demo-lit" },
            if let Some(html) = html {
                span { dangerous_inner_html: html }
            } else {
                span { "{plain}" }
            }
            Value { text: value }
            "\n"
        }
    }
}

/// The app's lines, with the running one lit and what each has worked out beside it. A release
/// lights its lines one after the other when the page has just shown its card held, in the same
/// `picture`. One that is shown outright has them all.
#[component]
fn Rule(run: Run, picture: u32) -> Element {
    /// How long a line stays lit before the next one that ran, in milliseconds.
    const LINE_MS: u32 = 170;
    let motion = use_context::<Motion>();
    // The picture a card is held in, or was let go in, and how many lines have lit since.
    let mut walk = use_signal(|| None::<(u32, usize)>);
    let mut walking = use_signal(|| None::<Task>);
    let (is_held, count) = match &run {
        Run::Idle => (false, 0),
        Run::Held(_) => (true, 0),
        Run::Released(lines) => (false, lines.len()),
    };
    use_effect(use_reactive!(|(is_held, count, picture)| {
        if let Some(task) = walking.take() {
            task.cancel();
        }
        if is_held {
            walk.set(Some((picture, 1)));
            return;
        }
        let is_walk = walk.peek().is_some_and(|(held, _)| held == picture);
        if count == 0 || !is_walk || demo_motion::is_reduced() {
            walk.set(None);
            return;
        }
        walking.set(Some(spawn(async move {
            for lit in 2..=count {
                let speed = *motion.speed.peek();
                TimeoutFuture::new(speed.wait(LINE_MS)).await;
                while *motion.held.peek() {
                    TimeoutFuture::new(FRAME).await;
                }
                walk.set(Some((picture, lit)));
            }
        })));
    }));
    let ran: &[Ran] = match &run {
        Run::Idle => &[],
        Run::Held(lines) => lines,
        Run::Released(lines) => {
            let lit = walk()
                .filter(|(held, _)| *held == picture && !demo_motion::is_reduced())
                .map_or(lines.len(), |(_, lit)| lit);
            lines.get(..lit).unwrap_or(lines)
        }
    };
    let lit = if is_held { ran.first() } else { ran.last() };
    let line = lit.map(|ran| ran.line);
    // A line can run twice: the last time counts.
    let value = |line: usize| {
        let ran = ran.iter().rev().find(|ran| ran.line == line)?;
        ran.value.clone()
    };
    let html = code_block::highlighted(CODE.code);
    let mut marked = html.map(|html| html.split('\n'));
    let mut lines = Vec::new();
    for (i, plain) in CODE.code.lines().enumerate() {
        lines.push((i, marked.as_mut().and_then(Iterator::next), plain, value(i)));
    }
    let rows = lines.len();
    let at = line.unwrap_or_default();
    let above = demo_player::window_start(at, rows);
    let below = rows.saturating_sub(above.saturating_add(demo_player::WINDOW));
    rsx! {
        div { class: "demo-code", style: "--demo-lines: {rows}",
            div { class: "demo-file", {CODE.file} }
            div { class: "code-block",
                div {
                    class: "demo-function",
                    style: "--demo-line: {at}; --demo-above: {above}; --demo-below: {below}",
                    pre {
                        class: "code-content scroll-fade-x",
                        // It only takes focus where it scrolls, and there the arrow keys scroll it.
                        onkeydown: |event| event.stop_propagation(),
                        code { class: "language-{CODE.lang}",
                            if line.is_some() {
                                span { class: "demo-band" }
                            }
                            for (i, html, plain, value) in lines {
                                Line { key: "{i}", html, plain, is_lit: line == Some(i), value }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The rule, the pile and the numbers, at a place. A press on the top card is the visitor's at any
/// time, a played scene's included.
#[component]
fn Swiping(place: Place<Zwipe>, visit: u32) -> Element {
    let layers =
        demo_motion::use_gentle_timeline(zwipe_demo::stretch(place.scene, place.step), visit);
    let mut pile = use_signal(|| None::<Rc<MountedData>>);
    let mut room = use_signal(|| UNMEASURED);
    let mut clock = use_signal(now);
    let mut turn = use_signal(Turn::default);
    let mut hand = use_signal(|| Hand::Played);
    let mut finger = use_signal(|| None::<Finger>);
    let mut taken_from = use_signal(|| 0);
    let mut over = use_signal(|| None::<(f64, f64)>);

    // Leaving the visitor's turn hands the page back to the timeline.
    use_effect(use_reactive!(|(place)| {
        let is_here = place.scene == YOURS;
        if is_here && *hand.peek() == Hand::Taking {
            hand.set(Hand::Taken);
        } else if !is_here && *hand.peek() == Hand::Taken {
            hand.set(Hand::Played);
            finger.set(None);
            turn.write().cancel(
                now(),
                Stage {
                    room: *room.peek(),
                    is_still: true,
                },
            );
        }
    }));

    let stage = Stage {
        room: room(),
        is_still: demo_motion::is_reduced(),
    };
    let is_visitors = match hand() {
        Hand::Played => false,
        Hand::Taking => true,
        Hand::Taken => place.scene == YOURS,
    };
    let at = clock();
    let layer_count = layers.len();
    let (id, time) = layers
        .last()
        .map_or((0, 0.0), |last| (last.id, time_of(last.value)));
    let shown: Vec<Shown> = layers
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !is_visitors || i.saturating_add(1) == layer_count)
        .map(|(_, layer)| {
            let time = time_of(layer.value);
            let is_turn = is_visitors || zwipe_demo::is_yours(time);
            let sight = if is_turn {
                turn.read().sight(at, stage)
            } else {
                zwipe_demo::sight(time, stage, &turn.read(), at)
            };
            Shown {
                id: if is_visitors { taken_from() } else { layer.id },
                fade: if is_visitors {
                    "opacity: 1".to_string()
                } else {
                    layer.value.style()
                },
                layer: Layer {
                    id: layer.id,
                    value: (),
                    leaving: layer.leaving,
                },
                sight,
            }
        })
        .collect();

    // While a card is up or the visitor's turn has motion left, the page is drawn and measured
    // every frame, so a card follows its rest through a scroll or a resize.
    let is_up = shown.iter().any(|shown| {
        shown.sight.finger.is_some() || shown.sight.cards.iter().any(|card| card.is_up)
    });
    let is_busy = is_up || turn.read().is_moving(at);
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|(is_busy)| {
        if let Some(task) = running.take() {
            task.cancel();
        }
        if !is_busy {
            return;
        }
        running.set(Some(spawn(async move {
            loop {
                TimeoutFuture::new(FRAME).await;
                let measured = pile.peek().as_ref().and_then(|pile| measure(pile));
                if let Some(measured) = measured.filter(|measured| *measured != *room.peek()) {
                    room.set(measured);
                }
                if turn.peek().is_moving(*clock.peek()) {
                    clock.set(now());
                }
            }
        })));
    }));
    // After every draw, before the browser paints it.
    let ups: Vec<(u32, usize, bool)> = shown
        .iter()
        .flat_map(|shown| {
            let cards = shown.sight.cards.iter();
            cards.map(|card| (shown.id, card.number, card.is_up))
        })
        .chain([(0, 0, shown.iter().any(|shown| shown.sight.finger.is_some()))])
        .collect();
    use_effect(use_reactive!(|(ups)| {
        let _ = ups;
        if let Some(pile) = pile.peek().as_ref() {
            raise(pile);
        }
    }));

    let press = move |event: PointerEvent, number: usize, sight: &Sight| {
        let at = event.client_coordinates();
        let is_mouse = event.pointer_type() == "mouse";
        let is_other = is_mouse && event.trigger_button() != Some(MouseButton::Primary);
        let is_scene_held = !is_visitors && sight.finger.is_some();
        // A top card that is off the pile, or on its way back to it, is taken by a press on any
        // card behind it.
        let is_top_up = sight
            .cards
            .iter()
            .any(|card| card.number == sight.top && card.is_up);
        if is_other
            || finger.peek().is_some()
            || at.x < EDGE
            || (number != sight.top && !is_top_up && !is_scene_held)
        {
            return;
        }
        let Some(pile) = pile.peek().clone() else {
            return;
        };
        event.prevent_default();
        let measured = measure(&pile).unwrap_or_else(|| *room.peek());
        room.set(measured);
        let stage = Stage {
            room: measured,
            ..stage
        };
        let when = moment(&event);
        let now = when.heard;
        if !is_visitors && !zwipe_demo::is_yours(time) {
            if let Some(taken) = Turn::taken(time, stage, now) {
                turn.set(taken);
            }
            taken_from.set(id);
            hand.set(Hand::Taking);
            let pile = Rc::clone(&pile);
            spawn(async move {
                // The browser is still handing out this press.
                TimeoutFuture::new(0).await;
                open_yours(&pile);
            });
        }
        let fresh = turn.peek().sight(now, stage);
        let sight = if is_scene_held { sight } else { &fresh };
        let start = sight.cards.iter().find(|card| card.number == sight.top);
        let start = start.map_or_else(Pose::default, |card| card.pose);
        turn.write().take((at.x, at.y), when, start, measured);
        clock.set(now);
        over.set(None);
        finger.set(Some(Finger {
            id: event.pointer_id(),
            is_mouse,
        }));
        capture(&pile, event.pointer_id());
    };
    let is_mine = move |event: &PointerEvent| {
        finger
            .peek()
            .is_some_and(|finger| finger.id == event.pointer_id())
    };
    let mut lose = move |event: PointerEvent| {
        if is_mine(&event) {
            finger.set(None);
            turn.write().cancel(now(), stage);
            clock.set(now());
        }
    };
    let (words, run, picture) = shown.last().map_or_else(
        || (String::new(), Run::Idle, 0),
        |shown| (shown.sight.words.clone(), shown.sight.run.clone(), shown.id),
    );
    let lean = over().map(|(x, y)| format!("--zwipe-x: {x:.3}; --zwipe-y: {y:.3}"));

    rsx! {
        Rule { run, picture }
        div { class: "demo-state zwipe",
            div { class: "demo-says zwipe-says", Fading { text: words } }
            div { class: "zwipe-area",
                div {
                    class: "zwipe-pile",
                    class: if lean.is_some() { "zwipe-over" },
                    style: lean,
                    onmounted: move |event| {
                        let mounted = event.data();
                        if let Some(measured) = measure(&mounted) {
                            room.set(measured);
                        }
                        pile.set(Some(mounted));
                    },
                    onpointermove: move |event| {
                        let at = event.client_coordinates();
                        let is_up = event.held_buttons().is_empty();
                        if is_mine(&event) {
                            // A mouse let go where the page couldn't see it.
                            if is_up && finger.peek().is_some_and(|finger| finger.is_mouse) {
                                lose(event);
                                return;
                            }
                            let when = moment(&event);
                            turn.write().drag((at.x, at.y), when);
                            clock.set(when.heard);
                        } else if is_up && event.pointer_type() == "mouse" {
                            let Some(measured) = pile.peek().as_ref().and_then(|pile| measure(pile)) else {
                                return;
                            };
                            let off = |at: f64, start: f64, size: f64| {
                                ((at - start) / size.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0)
                            };
                            over.set(Some((
                                off(at.x, measured.left, measured.width),
                                off(at.y, measured.top, measured.height),
                            )));
                        }
                    },
                    onpointerleave: move |_| over.set(None),
                    onpointerup: move |event| {
                        if !is_mine(&event) {
                            return;
                        }
                        let at = event.client_coordinates();
                        finger.set(None);
                        let when = moment(&event);
                        turn.write().let_go((at.x, at.y), when, stage);
                        clock.set(when.heard);
                    },
                    onpointercancel: lose,
                    onlostpointercapture: lose,
                    // The pile's `touch-action` alone doesn't keep a drag from the browser: a closed
                    // sheet's unseen backdrop lies over the page, and the browser can go by the
                    // backdrop's instead. Dioxus listens at the app's root, so the browser asks the
                    // page about every touch, and here a touch that began on the pile is refused.
                    ontouchmove: |event| event.prevent_default(),
                    for (key, card, fade, sight) in shown.iter().flat_map(|shown| {
                        let cards = shown.sight.cards.iter();
                        cards.map(|card| (
                            format!("{}-{}", shown.id, card.number),
                            *card,
                            shown.fade.clone(),
                            shown.sight.clone(),
                        ))
                    }) {
                        Face {
                            key: "{key}",
                            card,
                            is_thrown: card.number < sight.top,
                            room: stage.room,
                            fade,
                            onpress: {
                                let mut press = press;
                                move |event| press(event, card.number, &sight)
                            },
                        }
                    }
                    for shown in shown.iter() {
                        if let Some(((x, y), strength)) = shown.sight.finger {
                            div {
                                key: "finger-{shown.id}",
                                class: "zwipe-finger",
                                "data-up": "",
                                style: "left: {stage.room.left + x:.1}px; top: {stage.room.top + y:.1}px; {shown.fade}",
                                div { style: "opacity: {strength:.3}" }
                            }
                        }
                    }
                }
            }
            div { class: "zwipe-readout",
                div { class: "demo-pictures",
                    for shown in shown.iter() {
                        div {
                            key: "{shown.id}",
                            class: shown.layer.class(),
                            aria_hidden: shown.layer.hidden(),
                            style: "{shown.fade}",
                            Meters { reading: shown.sight.reading }
                            Counts { log: shown.sight.log.clone() }
                        }
                    }
                }
            }
        }
    }
}

/// How Zwipe reads a swipe: played scenes, and the visitor's own.
#[component]
pub(crate) fn ZwipeDemo() -> Element {
    let state = use_callback(move |(place, visit): (Place<Zwipe>, u32)| {
        rsx! {
            Swiping { place, visit }
        }
    });
    rsx! {
        // The app's swipe. Only this page loads it.
        document::Script { src: hand::SCRIPT }
        Player::<Zwipe> { title: "What counts as a swipe", state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Zwipe>();
    }

    #[test]
    fn a_card_off_the_pile_is_placed_in_the_window() {
        let pose = Pose {
            x: 12.0,
            y: -3.0,
            turn: 1.5,
        };
        let home = place_of(pose, false, UNMEASURED);
        let place = "translate: 12.0px -3.0px; rotate: 1.50deg; left: ";
        assert!(home.starts_with(place) && home.contains("left: 0; top: 0"));
        let up = place_of(pose, true, UNMEASURED);
        assert!(
            up.starts_with(place) && up.contains("width: 190.00px"),
            "{up}"
        );
    }
}
