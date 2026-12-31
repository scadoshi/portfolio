//! What moves in the demos: bytes that pour in, dock and fall away, parts that fly, and a
//! count that runs.
//!
//! Everything but the count is a CSS animation on an element that a step puts on the page. A pause
//! can stop it halfway, it ends as the plain element, and a step that leaves the element alone
//! never cuts it short.

use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::DockIcon;

use crate::components::layers::Layer;

/// When a read's bytes start to land in the buffer, in milliseconds after its packet sets off.
const POUR: usize = 340;
/// How long after the first byte the last one starts to land, in milliseconds.
const SPREAD: usize = 420;
/// How long a frame of the count shows, in milliseconds.
const TICK: u32 = 30;
/// How many frames the count runs for, about as long as the bytes pour.
const TICKS: usize = 18;
/// About how long a frame shows, in milliseconds.
pub(crate) const FRAME: u32 = 16;
/// A cross as heavy as the kit's `PLUS`, a filled outline for `DockIcon`. The kit has none.
pub(crate) const CROSS: &str = "M17.01 5.01Q18 4.02 18.99 5.01Q19.98 6 18.99 6.99L13.98 12L18.99 17.01Q19.98 18 18.99 18.99Q18 19.98 17.01 18.99L12 13.98L6.99 18.99Q6 19.98 5.01 18.99Q4.02 18 5.01 17.01L10.02 12L5.01 6.99Q4.02 6 5.01 5.01Q6 4.02 6.99 5.01L12 10.02Z";

/// How fast a demo plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Speed {
    /// Every time is as written.
    #[default]
    Normal,
    /// Everything takes half as long.
    Double,
}

impl Speed {
    /// The other speed.
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Normal => Self::Double,
            Self::Double => Self::Normal,
        }
    }

    /// How many milliseconds of the demo go by in one.
    const fn rate(self) -> u32 {
        match self {
            Self::Normal => 1,
            Self::Double => 2,
        }
    }

    /// How long `time` of the demo takes at this speed, both in milliseconds.
    pub(crate) fn wait(self, time: u32) -> u32 {
        time.checked_div(self.rate()).unwrap_or(time)
    }

    /// How much of the demo goes by in `elapsed` at this speed.
    fn over(self, elapsed: Duration) -> Duration {
        elapsed.saturating_mul(self.rate())
    }

    /// How many milliseconds of the demo go by in `elapsed` at this speed.
    pub(crate) fn played(self, elapsed: Duration) -> u32 {
        u32::try_from(self.over(elapsed).as_millis()).unwrap_or(u32::MAX)
    }
}

/// What the demo's moving parts need to know about it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    /// Whether anything was pressed yet. Until then the page is a still.
    pub live: Signal<bool>,
    /// Whether a pause holds every motion where it is.
    pub held: Signal<bool>,
    /// Whether the last press stepped back, to a step that eases in with its motion already done.
    pub rewound: Signal<bool>,
    /// Whether the demo is playing.
    pub playing: Signal<bool>,
    /// The speed it plays at.
    pub speed: Signal<Speed>,
}

impl Motion {
    /// How fast things move: a step by hand always takes its normal time.
    pub(crate) fn pace(self) -> Speed {
        if (self.playing)() {
            (self.speed)()
        } else {
            Speed::Normal
        }
    }
}

/// Keeps what moves in the demo at the speed it plays at. It runs again whenever `shown`, what the
/// demo has on the page, changes, since each step brings motions of its own.
pub(crate) fn use_pace<T: PartialEq + Copy + 'static>(motion: Motion, shown: T) {
    let mut following = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|shown| {
        // Only a new value matters, not what it is.
        let _ = shown;
        if let Some(task) = following.take() {
            task.cancel();
        }
        // A held motion takes its speed when it goes on.
        if (motion.held)() {
            return;
        }
        let speed = motion.pace();
        set_pace(speed, Reach::All);
        if speed == Speed::Normal {
            return;
        }
        // Safari starts some fades of the code over when the one around them ends, and those
        // start out at normal speed.
        following.set(Some(spawn(async move {
            loop {
                TimeoutFuture::new(FRAME).await;
                set_pace(speed, Reach::Strays);
            }
        })));
    }));
}

/// Which motions change their speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// All of them, one that is about to start included.
    All,
    /// The ones that run at another speed.
    Strays,
}

/// Has every motion in the demo's text and stage go on from where it is at `speed`. The fades at
/// the edges of the code follow its scrolling, not the clock, so they stay as they are.
#[cfg(target_arch = "wasm32")]
fn set_pace(speed: Speed, reach: Reach) {
    use web_sys::wasm_bindgen::JsCast;
    use web_sys::{Animation, DocumentTimeline, Element, KeyframeEffect};

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let is_in_demo = |animation: &Animation| {
        let effect = animation.effect();
        let effect = effect.and_then(|effect| effect.dyn_into::<KeyframeEffect>().ok());
        let target = effect.and_then(|effect| effect.target());
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        target.is_some_and(|target| {
            let demo = target.closest(".demo-summary, .demo-stage");
            demo.is_ok_and(|demo| demo.is_some())
        })
    };
    let rate = f64::from(speed.rate());
    for animation in document.get_animations() {
        let Ok(animation) = animation.dyn_into::<Animation>() else {
            continue;
        };
        let is_stray = !animation.pending() && animation.playback_rate().total_cmp(&rate).is_ne();
        if reach == Reach::Strays && !is_stray {
            continue;
        }
        let timeline = animation.timeline();
        let is_timed = timeline.is_some_and(|timeline| timeline.has_type::<DocumentTimeline>());
        if is_timed && is_in_demo(&animation) {
            animation.update_playback_rate(rate);
        }
    }
}

/// Without a browser nothing moves.
#[cfg(not(target_arch = "wasm32"))]
fn set_pace(_speed: Speed, _reach: Reach) {}

/// The time since the page opened.
#[cfg(target_arch = "wasm32")]
pub(crate) fn clock() -> Duration {
    let performance = web_sys::window().and_then(|window| window.performance());
    let seconds = performance.map_or(0.0, |performance| performance.now() / 1000.0);
    Duration::try_from_secs_f64(seconds).unwrap_or_default()
}

/// Without a browser no page opened.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn clock() -> Duration {
    Duration::ZERO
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

/// Starts a flight exactly over its source: the left edges of the two meet when it has a face, and
/// their middles when all of it flies.
#[cfg(target_arch = "wasm32")]
pub(crate) fn aim(event: &MountedEvent, source: &str, wait: u32) {
    use dioxus::web::WebEventExt;

    let Some(flight) = event.try_as_web_event() else {
        return;
    };
    let find = || {
        let from = source_of(&flight, source)?.get_bounding_client_rect();
        let middle = |of: &web_sys::DomRect| f64::midpoint(of.top(), of.bottom());
        let center = |of: &web_sys::DomRect| f64::midpoint(of.left(), of.right());
        if let Some(face) = flight.query_selector(".demo-face").ok()? {
            let face = face.get_bounding_client_rect();
            return Some((from.left() - face.left(), middle(&from) - middle(&face)));
        }
        let all = flight.get_bounding_client_rect();
        Some((center(&from) - center(&all), middle(&from) - middle(&all)))
    };
    // With no source on the page it turns into its label where it is.
    let (x, y) = find().unwrap_or_default();
    // A refused style only means it doesn't fly.
    let _ = flight.set_attribute(
        "style",
        &format!("--demo-x: {x}px; --demo-y: {y}px; --demo-wait: {wait}ms"),
    );
}

/// The element a flight sets off from, inside the state the flight is part of.
#[cfg(target_arch = "wasm32")]
fn source_of(flight: &web_sys::Element, source: &str) -> Option<web_sys::Element> {
    let state = flight.closest(".demo-state").ok()??;
    state.query_selector(source).ok()?
}

/// Tells the source of a flight that stays on the page when its copy lifts off, so it can make
/// way for it. The two are never drawn over each other.
#[cfg(target_arch = "wasm32")]
pub(crate) fn hand_over(event: &MountedEvent, source: &str, wait: u32) {
    use dioxus::web::WebEventExt;

    let from = event.try_as_web_event();
    if let Some(from) = from.and_then(|flight| source_of(&flight, source)) {
        // Refused attributes only mean the source stays as it is.
        let _ = from.set_attribute("style", &format!("--demo-wait: {wait}ms"));
        let _ = from.set_attribute("data-lifted", "");
    }
}

/// Without a browser nothing lifts off.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn hand_over(_event: &MountedEvent, _source: &str, _wait: u32) {}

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
                TimeoutFuture::new(motion.pace().wait(TICK)).await;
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

/// How long a step that starts elsewhere on the timeline takes to close in on it, in seconds.
const CLOSE_IN: f64 = 0.6;
/// How long one picture takes to fade into the next, in seconds: the `--demo-in` of main.css.
const FADE: f64 = 0.24;

/// Where a demo that draws itself from a timeline is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Moment {
    /// On the timeline, in seconds.
    pub time: f64,
    /// How far the page has turned from one layout to another, from 0 to 1. A step by hand runs
    /// through the timeline too fast for this to follow it.
    pub turn: f64,
}

/// How a demo that draws itself from a timeline catches up with it, after a step by hand or a press
/// of play that cuts one short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glide {
    /// In about a second, however far it is.
    Brisk,
    /// Not much faster than it plays, for a body that goes back and forth on the way.
    Gentle,
}

/// The part of a demo's timeline that one step plays, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stretch {
    pub from: u32,
    pub to: u32,
}

impl Stretch {
    /// How long it is, in milliseconds.
    pub(crate) const fn length(self) -> u32 {
        self.to.saturating_sub(self.from)
    }

    /// Its start and end in seconds.
    fn seconds(self) -> (f64, f64) {
        (f64::from(self.from) / 1000.0, f64::from(self.to) / 1000.0)
    }

    /// Where the timeline is once this has played for `played` seconds, having been at `start`
    /// before; `None` once it is at the end. A start elsewhere closes in on it over the first
    /// moments, so nothing jumps.
    fn play(self, start: f64, played: f64) -> Option<f64> {
        self.play_from(start, played, CLOSE_IN)
    }

    /// The same, but the further off the start is the longer it takes to close in, up to the whole
    /// stretch.
    fn play_gently(self, start: f64, played: f64) -> Option<f64> {
        let (from, to) = self.seconds();
        let close_in = (start - from).abs().min(to - from).max(CLOSE_IN);
        self.play_from(start, played, close_in)
    }

    fn play_from(self, start: f64, played: f64, close_in: f64) -> Option<f64> {
        let (from, to) = self.seconds();
        let off = (start - from) * (1.0 - smooth(played / close_in));
        (from + played < to).then_some(from + played + off)
    }

    /// The same for a step by hand, which eases from `start` straight to the end in about a second.
    fn ease(self, start: f64, played: f64) -> Option<f64> {
        let (_, to) = self.seconds();
        self.ease_over(start, played, ((to - start).abs() / 4.0).clamp(0.5, 1.1))
    }

    /// The same at about the pace it plays at, and a little faster on the way back.
    fn ease_gently(self, start: f64, played: f64) -> Option<f64> {
        let (_, to) = self.seconds();
        let share = if to < start { 0.55 } else { 0.85 };
        let time = ((to - start).abs() * share).clamp(0.35, 2.2);
        self.ease_over(start, played, time)
    }

    fn ease_over(self, start: f64, played: f64, time: f64) -> Option<f64> {
        let (_, to) = self.seconds();
        (played < time).then(|| (to - start).mul_add(smooth(played / time), start))
    }

    /// How far the page is turned once this has played for `played` seconds, having been at `start`
    /// before. A start elsewhere closes in as the time does, but never runs through the turns in
    /// between.
    fn play_turn(self, start: Moment, played: f64, at: fn(f64) -> Moment) -> f64 {
        let (from, _) = self.seconds();
        let off = (start.turn - at(from).turn) * (1.0 - smooth(played / CLOSE_IN));
        at(from + played).turn + off
    }

    /// The same for a step by hand, which turns the page at once however far it goes.
    fn ease_turn(self, start: Moment, played: f64, at: fn(f64) -> Moment) -> f64 {
        /// How long the page takes to turn, in seconds. No step by hand is shorter.
        const TURN: f64 = 0.5;
        let (_, to) = self.seconds();
        (at(to).turn - start.turn).mul_add(smooth(played / TURN), start.turn)
    }
}

/// `part` of the way from 0 to 1, starting and stopping gently.
fn smooth(part: f64) -> f64 {
    let part = part.clamp(0.0, 1.0);
    part * part * 2.0f64.mul_add(-part, 3.0)
}

/// What a demo that draws itself from a timeline has on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Picture {
    /// Where on the timeline it is drawn, in seconds.
    pub time: f64,
    /// Which picture it is. Every jump on the timeline brings another.
    id: u32,
    /// How much of it shows, from 0 to 1.
    strength: f64,
}

impl Picture {
    /// The only one on the page.
    const fn alone(time: f64, id: u32) -> Self {
        Self {
            time,
            id,
            strength: 1.0,
        }
    }

    /// The style that fades it.
    pub(crate) fn style(self) -> String {
        format!("opacity: {:.3}", self.strength)
    }
}

/// How a demo gets from what is on the page to a step.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Course {
    stretch: Stretch,
    is_playing: bool,
    /// Whether it opens on a picture of its own, with nothing drawn from the time in between.
    is_jump: bool,
    glide: Glide,
    /// Where it starts out.
    start: Moment,
}

impl Course {
    /// The way to `stretch` from `last`, the one before it, with `shown` on the page. By hand, only
    /// a step in the same visit to a scene runs through the timeline. In play, only one that goes
    /// on where the last one ended.
    fn new(
        (last, last_visit): (Stretch, u32),
        (stretch, visit): (Stretch, u32),
        is_playing: bool,
        shown: Moment,
    ) -> Self {
        let (from, to) = stretch.seconds();
        let (is_next, opening) = if is_playing {
            (last.to == stretch.from, from)
        } else {
            (last_visit == visit, to)
        };
        let is_jump = !is_next && (shown.time - opening).abs() > f64::EPSILON;
        let time = if is_jump { opening } else { shown.time };
        Self {
            stretch,
            is_playing,
            is_jump,
            glide: Glide::Brisk,
            start: Moment { time, ..shown },
        }
    }

    /// Where the demo is after `played` seconds; `None` once it is at the stretch's end.
    fn moment(self, played: f64, at: fn(f64) -> Moment) -> Option<Moment> {
        let Self { stretch, start, .. } = self;
        let time = match (self.is_playing, self.glide) {
            (true, Glide::Brisk) => stretch.play(start.time, played),
            (true, Glide::Gentle) => stretch.play_gently(start.time, played),
            (false, Glide::Brisk) => stretch.ease(start.time, played),
            (false, Glide::Gentle) => stretch.ease_gently(start.time, played),
        };
        let turn = if self.is_playing {
            stretch.play_turn(start, played, at)
        } else {
            stretch.ease_turn(start, played, at)
        };
        time.map(|time| Moment { time, turn })
    }
}

/// `part` of the way from 0 to 1 on the player's own curve, the `--demo-ease` of main.css:
/// `cubic-bezier(0.2, 0.8, 0.3, 1)`.
pub(crate) fn ease(part: f64) -> f64 {
    /// How often to halve the search for the point `part` along the curve, enough for four digits.
    const HALVINGS: u32 = 16;
    let bezier = |first: f64, second: f64, at: f64| {
        let left = 1.0 - at;
        3.0 * left * at * left.mul_add(first, at * second) + at * at * at
    };
    let part = part.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(low, high);
        if bezier(0.2, 0.3, middle) < part {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(0.8, 1.0, high)
}

/// The pictures on the page `part` of the way through a fade that began with `before` on it. The
/// last one takes what strength the others lose, so together they always have all of it, however
/// many jumps cut each other short. At the end the last one is alone.
fn fade(before: &[Picture], now: Moment, part: f64) -> Vec<Picture> {
    let Some((&last, others)) = before.split_last() else {
        return Vec::new();
    };
    let left = if part < 1.0 { 1.0 - ease(part) } else { 0.0 };
    let mut pictures = Vec::new();
    if left > 0.0 {
        pictures.extend(others.iter().map(|&picture| Picture {
            strength: picture.strength * left,
            ..picture
        }));
    }
    pictures.push(Picture {
        time: now.time,
        strength: (1.0 - last.strength).mul_add(-left, 1.0),
        ..last
    });
    pictures
}

/// The pictures of a demo that draws itself from a timeline, the one on show last. Whenever the
/// step changes, its `stretch` plays, or eases by when the step was made by hand. A step to
/// another `visit` to a scene opens on a picture of its own, which fades in over the one there. A
/// still and a visitor who wants no motion get the stretch's end.
pub(crate) fn use_timeline(stretch: Stretch, visit: u32) -> Vec<Layer<Picture>> {
    use_moment(stretch, visit, |time| Moment { time, turn: 0.0 }).1
}

/// The same for a body in motion: a step by hand keeps near the pace the timeline plays at, so what
/// goes back and forth on the way doesn't flail.
pub(crate) fn use_gentle_timeline(stretch: Stretch, visit: u32) -> Vec<Layer<Picture>> {
    let still = |time| Moment { time, turn: 0.0 };
    follow(stretch, visit, still, Glide::Gentle).1
}

/// The same for a demo whose page turns on the way, with how far it has. `at` says how far that is
/// at a time.
pub(crate) fn use_moment(
    stretch: Stretch,
    visit: u32,
    at: fn(f64) -> Moment,
) -> (f64, Vec<Layer<Picture>>) {
    follow(stretch, visit, at, Glide::Brisk)
}

fn follow(
    stretch: Stretch,
    visit: u32,
    at: fn(f64) -> Moment,
    glide: Glide,
) -> (f64, Vec<Layer<Picture>>) {
    let motion = use_context::<Motion>();
    let (_, end) = stretch.seconds();
    let mut turn = use_signal(|| at(end).turn);
    let mut shown = use_signal(|| vec![Picture::alone(end, 0)]);
    let mut last = use_signal(|| (stretch, visit));
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|(stretch, visit)| {
        if let Some(task) = running.take() {
            task.cancel();
        }
        let before = last.replace((stretch, visit));
        let (_, end) = stretch.seconds();
        let mut pictures = shown.peek().clone();
        let Some(&Picture { time, id, .. }) = pictures.last() else {
            return;
        };
        if !*motion.live.peek() || is_reduced() {
            turn.set(at(end).turn);
            shown.set(vec![Picture::alone(end, id)]);
            return;
        }
        let now = Moment {
            time,
            turn: *turn.peek(),
        };
        let course = Course {
            glide,
            ..Course::new(before, (stretch, visit), *motion.playing.peek(), now)
        };
        if course.is_jump {
            pictures.push(Picture {
                time: course.start.time,
                id: id.wrapping_add(1),
                strength: 0.0,
            });
            shown.set(pictures.clone());
        }
        running.set(Some(spawn(async move {
            let mut played = Duration::ZERO;
            let mut faded = Duration::ZERO;
            let mut last = clock();
            loop {
                TimeoutFuture::new(FRAME).await;
                let now = clock();
                let passed = now.saturating_sub(last);
                last = now;
                if *motion.held.peek() {
                    continue;
                }
                played = played.saturating_add(motion.pace().over(passed));
                // A fade takes the same time at any speed, and a late frame holds it up instead of
                // skipping most of it.
                faded = faded.saturating_add(passed.min(Duration::from_millis(FRAME.into())));
                let part = faded.as_secs_f64() / FADE;
                let moment = course.moment(played.as_secs_f64(), at);
                let now = moment.unwrap_or_else(|| at(end));
                turn.set(now.turn);
                shown.set(fade(&pictures, now, part));
                if moment.is_none() && part >= 1.0 {
                    return;
                }
            }
        })));
    }));
    let pictures = shown();
    let on_show = pictures.last().map(|picture| picture.id);
    let layers = pictures.into_iter().map(|picture| Layer {
        id: picture.id,
        value: picture,
        leaving: Some(picture.id) != on_show,
    });
    (turn(), layers.collect())
}

/// An arrow beside a label.
#[component]
pub(crate) fn Arrow(path: &'static str) -> Element {
    rsx! {
        span { class: "demo-into",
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
    fn a_demo_starts_at_normal_speed_which_changes_no_time() {
        assert_eq!(Speed::default(), Speed::Normal);
        for time in [0, 1, 240, 1301, 4240] {
            assert_eq!(Speed::Normal.wait(time), time);
            let elapsed = Duration::from_millis(u64::from(time));
            assert_eq!(Speed::Normal.played(elapsed), time);
        }
    }

    #[test]
    fn double_speed_halves_every_wait_and_plays_twice_as_much() {
        assert_eq!(Speed::Double.wait(1300), 650);
        assert_eq!(Speed::Double.wait(TICK), TICK / 2);
        assert_eq!(Speed::Double.played(Duration::from_micros(400_500)), 801);
        assert_eq!(Speed::Double.toggled(), Speed::Normal);
        assert_eq!(Speed::Normal.toggled(), Speed::Double);
    }

    #[test]
    fn a_stretch_starts_where_the_timeline_was_and_ends_at_its_end() {
        let stretch = Stretch {
            from: 3000,
            to: 5000,
        };
        for start in [0.0, 3.0, 4.2, 47.5] {
            for step in [Stretch::play, Stretch::ease] {
                assert_eq!(step(stretch, start, 0.0), Some(start));
                assert_eq!(step(stretch, start, 2.0), None);
            }
        }
        assert_eq!(stretch.play(3.0, 1.5), Some(4.5));
        assert_eq!(stretch.play(47.5, 1.5), Some(4.5));
    }

    #[test]
    fn a_gentle_glide_never_runs_much_faster_than_the_timeline_plays() {
        let stretch = Stretch {
            from: 11_100,
            to: 14_900,
        };
        for step in [Stretch::play_gently, Stretch::ease_gently] {
            assert_eq!(step(stretch, 11.1, 0.0), Some(11.1));
            assert_eq!(step(stretch, 11.1, 3.9), None);
        }
        for (is_playing, start) in [(true, 8.6), (false, 11.1), (false, 17.1)] {
            let step = |played| {
                if is_playing {
                    stretch.play_gently(start, played)
                } else {
                    stretch.ease_gently(start, played)
                }
            };
            let times = (0..400).map_while(|tick| step(f64::from(tick) / 100.0));
            let times: Vec<f64> = times.collect();
            let fastest = times
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs() * 100.0);
            assert!(fastest.fold(0.0, f64::max) < 2.8, "from {start}");
        }
    }

    /// Three scenes of two steps each: the stretches, end to end, with the scene as the visit.
    fn scenes() -> Vec<(Stretch, u32)> {
        let ends = [0, 3000, 6000, 9000, 12000, 15000, 18000];
        let stretches = ends.iter().zip(ends.iter().skip(1));
        stretches
            .zip([0, 0, 1, 1, 2, 2])
            .map(|((&from, &to), visit)| (Stretch { from, to }, visit))
            .collect()
    }

    /// A page that turns from 9 to 10 seconds.
    fn turning(time: f64) -> Moment {
        Moment {
            time,
            turn: smooth(time - 9.0),
        }
    }

    /// Where the demo is on every frame of a step from `last`'s end.
    fn frames(last: (Stretch, u32), next: (Stretch, u32), is_playing: bool) -> Vec<Moment> {
        let shown = turning(last.0.seconds().1);
        let course = Course::new(last, next, is_playing, shown);
        (0..240)
            .map_while(|frame| course.moment(f64::from(frame) / 60.0, turning))
            .collect()
    }

    #[test]
    fn a_jump_never_draws_a_time_between_the_two() {
        for last in scenes() {
            for next in scenes() {
                let (from, to) = next.0.seconds();
                if last.1 != next.1 {
                    let times: Vec<_> = frames(last, next, false)
                        .iter()
                        .map(|now| now.time)
                        .collect();
                    assert!(
                        times.iter().all(|time| (*time - to).abs() < f64::EPSILON),
                        "{last:?} {next:?} {times:?}"
                    );
                }
                if last.0.to != next.0.from {
                    let times: Vec<_> = frames(last, next, true)
                        .iter()
                        .map(|now| now.time)
                        .collect();
                    let own = from..=to;
                    assert!(
                        times.iter().all(|time| own.contains(time)),
                        "{last:?} {next:?} {times:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_jump_turns_the_page_from_where_it_was() {
        let scenes = scenes();
        for (last, next) in [(scenes[0], scenes[4]), (scenes[5], scenes[0])] {
            let turns: Vec<_> = frames(last, next, false)
                .iter()
                .map(|now| now.turn)
                .collect();
            assert_eq!(turns.first(), Some(&turning(last.0.seconds().1).turn));
            let end = turning(next.0.seconds().1).turn;
            assert!(turns.last().is_some_and(|turn| (turn - end).abs() < 0.01));
            assert!(
                turns.is_sorted() || turns.iter().rev().is_sorted(),
                "{turns:?}"
            );
        }
    }

    #[test]
    fn a_step_in_the_same_scene_runs_its_own_stretch() {
        let scenes = scenes();
        for (last, next) in [(scenes[2], scenes[3]), (scenes[3], scenes[2])] {
            let shown = turning(last.0.seconds().1);
            let course = Course::new(last, next, false, shown);
            assert!(!course.is_jump);
            assert_eq!(course.moment(0.0, turning), Some(shown));
        }
        // In play, the first step of a scene goes on from the last one of the scene before it.
        let course = Course::new(scenes[1], scenes[2], true, turning(6.0));
        assert!(!course.is_jump);
    }

    #[test]
    fn a_fade_does_less_than_half_of_itself_in_a_frame() {
        let mut last = 0.0;
        for frame in 0..=15 {
            let now = ease(f64::from(frame) / 15.0);
            assert!(
                (0.0..0.35).contains(&(now - last)),
                "frame {frame}: {last} to {now}"
            );
            last = now;
        }
        assert!((last - 1.0).abs() < 1e-9);
    }

    #[test]
    fn pictures_keep_all_their_strength_however_fast_the_jumps_come() {
        let mut pictures = vec![Picture::alone(0.0, 0)];
        for id in 1..=6 {
            pictures.push(Picture {
                strength: 0.0,
                ..Picture::alone(f64::from(id), id)
            });
            let before = pictures.clone();
            for part in [0.0, 0.1, 0.3] {
                pictures = fade(&before, turning(f64::from(id)), part);
                let sum: f64 = pictures.iter().map(|picture| picture.strength).sum();
                assert!((sum - 1.0).abs() < 1e-9, "jump {id} at {part}: {sum}");
            }
        }
        let done = fade(&pictures, turning(6.0), 1.0);
        assert_eq!(done, [Picture::alone(6.0, 6)]);
    }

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
