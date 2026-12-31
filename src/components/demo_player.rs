//! The player every demo runs in: play, pause and step back and forward through scenes, with the
//! line of source that is running beside what it does.

use std::marker::PhantomData;
use std::time::Duration;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::Chip;
use orangui::icons::{CHEVRON_LEFT, DockIcon, PLAY};

use crate::components::code_block;
use crate::components::demo_motion::{self, Motion, Speed};
use crate::components::layers::{Fading, Laid, use_layers};
use crate::demo::Excerpt;

/// How many lines of code a phone shows at once. `--demo-window` in main.css says the same.
pub(crate) const WINDOW: usize = 9;
/// How long a step takes to ease in, in milliseconds. `--demo-in` in main.css says the same.
pub(crate) const EASE: u32 = 240;
/// The pause icon, two bars as tall as the kit's `PLAY`.
const PAUSE: &str = "M6.8 4.2H8.6Q10 4.2 10 5.6V18.4Q10 19.8 8.6 19.8H6.8Q5.4 19.8 5.4 18.4V5.6Q5.4 4.2 6.8 4.2ZM15.4 4.2H17.2Q18.6 4.2 18.6 5.6V18.4Q18.6 19.8 17.2 19.8H15.4Q14 19.8 14 18.4V5.6Q14 4.2 15.4 4.2Z";
/// A chevron pointing right, the kit's `CHEVRON_LEFT` turned around.
const CHEVRON_RIGHT: &str = "M8.01 5.99 14.02 12 8.01 18.01Q7.02 19 8.01 19.99Q8.51 20.48 9 20.48Q9.49 20.48 9.99 19.99L16.99 12.99Q17.48 12.49 17.48 12Q17.48 11.51 16.99 11.01L9.99 4.01Q9.49 3.52 9 3.52Q8.51 3.52 8.01 4.01Q7.02 5 8.01 5.99Z";

/// What the controls say about a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Heading {
    /// The name on its button.
    pub name: &'static str,
    /// What to watch for, with keys and commands between backticks.
    pub summary: &'static str,
}

/// What the player needs to know about a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cue {
    /// The function on show.
    pub code: &'static Excerpt,
    /// The index of the line that is running; `None` while the code is out of sight.
    pub line: Option<usize>,
    /// How long the step's motion takes at most, in milliseconds. The dwell always outlasts it.
    pub moving: u32,
    /// How long the step takes to read, in milliseconds.
    pub reading: u32,
}

/// A demo's scenes and steps, each counted from 0.
pub(crate) trait Script: Copy + PartialEq + 'static {
    /// Whether the demo's own state places the code, with [`Panel`], and not the player.
    const PLACES_CODE: bool = false;
    /// Whether play goes on through the rest of a step that a pause stopped. Otherwise the step's
    /// motion goes on and its time to be read starts over.
    const RESUMES: bool = false;

    /// The scene at `index`; `None` past the last one.
    fn scene(index: usize) -> Option<Heading>;

    /// A step of a scene; `None` past either's last one.
    fn cue(scene: usize, step: usize) -> Option<Cue>;
}

/// A place in a demo: a scene and a step in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Place<S> {
    pub scene: usize,
    pub step: usize,
    script: PhantomData<S>,
}

impl<S: Script> Place<S> {
    /// The first scene's first step.
    pub(crate) const START: Self = Self::opening(0);

    /// The first step of `scene`.
    const fn opening(scene: usize) -> Self {
        Self {
            scene,
            step: 0,
            script: PhantomData,
        }
    }

    /// What the player shows here.
    fn cue(self) -> Option<Cue> {
        S::cue(self.scene, self.step)
    }

    /// The next step, or the next scene's first; `None` after the last scene's last.
    pub(crate) fn next(self) -> Option<Self> {
        let step = self.step.saturating_add(1);
        let next = Self { step, ..self };
        let opening = Self::opening(self.scene.saturating_add(1));
        [next, opening]
            .into_iter()
            .find(|place| place.cue().is_some())
    }

    /// The step before, or the last one of the scene before; `None` at [`Self::START`].
    pub(crate) fn back(self) -> Option<Self> {
        if let Some(step) = self.step.checked_sub(1) {
            return Some(Self { step, ..self });
        }
        let opening = Self::opening(self.scene.checked_sub(1)?);
        let steps = std::iter::successors(Some(opening), |place| {
            let step = place.step.saturating_add(1);
            Some(Self { step, ..*place }).filter(|next| next.cue().is_some())
        });
        steps.last()
    }

    /// How long the step stays up while playing, in milliseconds: the time to ease in, then the
    /// time to read it.
    pub(crate) fn dwell(self) -> u32 {
        let reading = self.cue().map_or(0, |cue| cue.reading);
        reading.saturating_add(EASE)
    }

    /// How long the step's motion takes at most, in milliseconds.
    pub(crate) fn moving(self) -> u32 {
        self.cue().map_or(EASE, |cue| cue.moving)
    }

    /// What is left of the step once `played` milliseconds of it are over: the time until it
    /// comes to rest, then the time to the next step.
    fn left(self, played: u32) -> (u32, u32) {
        let moving = self.moving();
        (
            moving.saturating_sub(played),
            self.dwell().saturating_sub(moving.max(played)),
        )
    }
}

/// The most lines any step's code has, which the code's box is sized to so it never changes
/// height.
fn tallest<S: Script>() -> usize {
    std::iter::successors(Some(Place::<S>::START), |place| place.next())
        .filter_map(|place| Some(place.cue()?.code.code.lines().count()))
        .max()
        .unwrap_or_default()
}

/// The first of the [`WINDOW`] lines a phone shows of a `lines` long function, keeping `line` near
/// the middle.
pub(crate) fn window_start(line: usize, lines: usize) -> usize {
    line.saturating_sub(WINDOW / 2)
        .min(lines.saturating_sub(WINDOW))
}

/// The row line `line` starts on, when the line at `tall` takes two.
pub(crate) fn row(line: usize, tall: Option<usize>) -> usize {
    line.saturating_add(usize::from(tall.is_some_and(|tall| tall < line)))
}

/// A function on show and its running line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Running {
    code: &'static Excerpt,
    line: Option<usize>,
    /// The line that takes two rows. Every other one takes one.
    tall: Option<usize>,
}

/// The code on show, a band behind the running line. Within a function the band slides; another
/// function fades in with its own band already in place, scrolled to its start.
#[component]
fn Code(code: &'static Excerpt, line: Option<usize>, tall: Option<usize>) -> Element {
    let same_function = |old: &Running, new: &Running| old.code == new.code;
    let mut height = use_signal(|| None::<f64>);
    let style = height().map(|height| format!("--demo-height: {height:.1}px"));
    rsx! {
        div { class: "code-block layers", style,
            for layer in use_layers(Running { code, line, tall }, same_function) {
                Function {
                    key: "{layer.id}",
                    class: layer.class(),
                    hidden: layer.hidden(),
                    running: layer.value,
                    onheight: move |now| {
                        if !layer.leaving && *height.peek() != Some(now) {
                            height.set(Some(now));
                        }
                    },
                }
            }
        }
    }
}

/// One function in the code's box. `onheight` is told how tall it is, in pixels.
#[component]
fn Function(
    class: &'static str,
    hidden: Option<&'static str>,
    running: Running,
    onheight: EventHandler<f64>,
) -> Element {
    let Running { code, line, tall } = running;
    let html = code_block::highlighted(code.code);
    let mut marked = html.map(|html| html.split('\n'));
    let mut lines = Vec::new();
    for (i, plain) in code.code.lines().enumerate() {
        lines.push((i, marked.as_mut().and_then(Iterator::next), plain));
    }
    let at = row(line.unwrap_or_default(), tall);
    let rows = row(lines.len(), tall);
    let above = window_start(at, rows);
    let below = rows.saturating_sub(above.saturating_add(WINDOW));
    rsx! {
        div {
            class: "{class} demo-function",
            aria_hidden: hidden,
            style: "--demo-line: {at}; --demo-above: {above}; --demo-below: {below}",
            onresize: move |event| {
                if let Ok(size) = event.get_border_box_size() {
                    onheight(size.height);
                }
            },
            pre {
                class: "code-content scroll-fade-x",
                // It only takes focus where it scrolls, and there the arrow keys scroll it.
                onkeydown: |event| event.stop_propagation(),
                code { class: "language-{code.lang}",
                    if line.is_some() {
                        span {
                            class: "demo-band",
                            class: if line == tall { "demo-tall" },
                        }
                    }
                    for (i, html, plain) in lines {
                        span {
                            key: "{i}",
                            class: "demo-line",
                            class: if line == Some(i) { "demo-lit" },
                            class: if tall == Some(i) { "demo-tall" },
                            if let Some(html) = html {
                                span { dangerous_inner_html: html }
                            } else {
                                span { "{plain}" }
                            }
                            "\n"
                        }
                    }
                }
            }
        }
    }
}

/// A row's label, out of sight while the row is empty but keeping its room.
#[component]
pub(crate) fn Label(text: &'static str, empty: bool) -> Element {
    rsx! {
        dt { class: if empty { "demo-label demo-empty" } else { "demo-label" }, "{text}" }
    }
}

/// The button that plays and pauses: the icon for what a press does.
#[component]
fn PlayButton(playing: bool, disabled: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let name = if playing { "Pause" } else { "Play" };
    rsx! {
        button {
            class: "btn-action btn-icon",
            r#type: "button",
            disabled,
            aria_pressed: "{playing}",
            aria_label: name,
            title: name,
            onclick,
            span { class: "layers",
                for layer in use_layers(playing, PartialEq::eq) {
                    span { key: "{layer.id}", class: layer.class(),
                        DockIcon { path: if layer.value { PAUSE } else { PLAY } }
                    }
                }
            }
        }
    }
}

/// A button that moves one step. With no step to move to it does nothing and says so, but stays
/// focusable, so the arrow keys go on working after a press on it reaches an end.
#[component]
fn StepButton(
    name: &'static str,
    path: &'static str,
    disabled: bool,
    is_at_end: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "btn-action btn-icon",
            r#type: "button",
            disabled,
            aria_disabled: is_at_end.then_some("true"),
            aria_label: name,
            title: name,
            onclick,
            DockIcon { path }
        }
    }
}

/// The button that doubles the speed the demo plays at, lit while it does.
#[component]
fn SpeedButton(speed: Speed, disabled: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let is_double = speed == Speed::Double;
    rsx! {
        button {
            class: "btn-action btn-icon demo-speed",
            class: if is_double { "selected" },
            r#type: "button",
            disabled,
            aria_pressed: "{is_double}",
            aria_label: "Double speed",
            title: "Double speed",
            onclick,
            "2x"
        }
    }
}

/// Where a demo is, how it plays, and what a press does.
struct Controls<S: 'static> {
    place: Signal<Place<S>>,
    /// Counts visits to a scene, each of which starts with its bytes on their way in.
    visit: Signal<u32>,
    /// Counts presses, so a playing loop that a later press replaced knows to stop.
    turn: Signal<u32>,
    /// Whether the step that is playing has yet to come to rest.
    moving: Signal<bool>,
    /// How much of the step was over when it last went on, in milliseconds, and when that was.
    since: Signal<(u32, Duration)>,
    motion: Motion,
}

impl<S> Clone for Controls<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Controls<S> {}

impl<S: Script> Controls<S> {
    fn new() -> Self {
        Self {
            place: Signal::new(Place::START),
            visit: Signal::new(0),
            turn: Signal::new(0),
            moving: Signal::new(false),
            since: Signal::new((0, Duration::ZERO)),
            motion: Motion {
                live: Signal::new(false),
                held: Signal::new(false),
                rewound: Signal::new(false),
                playing: Signal::new(false),
                speed: Signal::new(Speed::default()),
            },
        }
    }

    /// Shows `to`, on the way forward.
    fn go(mut self, to: Place<S>) {
        if to.step == 0 {
            self.next_visit();
        }
        self.motion.rewound.set(false);
        self.place.set(to);
    }

    fn next_visit(mut self) {
        let visit = (self.visit)();
        self.visit.set(visit.wrapping_add(1));
    }

    fn next_turn(mut self) {
        let turn = (self.turn)();
        self.turn.set(turn.wrapping_add(1));
    }

    /// Stops playing. Anything that moves goes on to its end.
    fn stop(mut self) {
        self.next_turn();
        self.motion.live.set(true);
        self.motion.playing.set(false);
        self.motion.held.set(false);
    }

    fn forward(self) {
        if let Some(next) = (self.place)().next() {
            self.stop();
            self.go(next);
        }
    }

    fn back(mut self) {
        let now = (self.place)();
        if let Some(last) = now.back() {
            self.stop();
            if last.scene != now.scene {
                self.next_visit();
            }
            self.motion.rewound.set(true);
            self.place.set(last);
        }
    }

    /// Opens the scene at `index`.
    fn open(self, index: usize) {
        self.stop();
        self.go(Place::opening(index));
    }

    /// Plays, or pauses and holds every motion where it is.
    fn play(mut self) {
        if (self.motion.playing)() {
            let played = self.played();
            self.stop();
            self.motion.held.set(true);
            self.since.set((played, demo_motion::clock()));
            return;
        }
        let is_first = (self.turn)() == 0;
        let is_resuming = (self.motion.held)() && (self.moving)();
        self.stop();
        self.motion.playing.set(true);
        // The press shows something at once: the rest of a motion a pause stopped, the still's
        // bytes on their way in, or the next step.
        if is_first && !demo_motion::is_reduced() {
            self.go(Place::START);
        } else if !is_resuming {
            self.go((self.place)().next().unwrap_or(Place::START));
        }
        let paused_at = (self.since)().0;
        let played = if is_resuming && S::RESUMES {
            paused_at
        } else {
            0
        };
        self.run(played);
    }

    /// How much of the step has played, in milliseconds.
    fn played(self) -> u32 {
        let (before, at) = (self.since)();
        let elapsed = demo_motion::clock().saturating_sub(at);
        before.saturating_add((self.motion.speed)().played(elapsed))
    }

    /// Changes the speed. A step that is playing goes on from where it is.
    fn change_speed(mut self) {
        let played = self.played();
        let speed = (self.motion.speed)();
        self.motion.speed.set(speed.toggled());
        if (self.motion.playing)() {
            // The timer that runs is for the old speed, so what is left gets a new one.
            self.next_turn();
            self.run(played);
        }
    }

    /// Plays on from `played` milliseconds into the step, until the end or the next press.
    fn run(mut self, played: u32) {
        let mine = (self.turn)();
        let speed = (self.motion.speed)();
        let mut left = (self.place)().left(played);
        self.since.set((played, demo_motion::clock()));
        self.moving.set(left.0 > 0);
        spawn(async move {
            loop {
                let (motion, rest) = left;
                TimeoutFuture::new(speed.wait(motion)).await;
                if (self.turn)() != mine {
                    return;
                }
                self.moving.set(false);
                TimeoutFuture::new(speed.wait(rest)).await;
                if (self.turn)() != mine {
                    return;
                }
                let Some(next) = (self.place)().next() else {
                    self.motion.playing.set(false);
                    return;
                };
                self.go(next);
                self.since.set((0, demo_motion::clock()));
                self.moving.set(true);
                left = next.left(0);
            }
        });
    }
}

/// A file's name over its code on show, in a box `lines` tall. The line at `tall` breaks where it
/// has to and takes two rows.
#[component]
pub(crate) fn Panel(
    code: &'static Excerpt,
    line: Option<usize>,
    lines: usize,
    #[props(!optional)] tall: Option<usize>,
) -> Element {
    rsx! {
        div { class: "demo-code", style: "--demo-lines: {lines}",
            div { class: "demo-file",
                Fading { text: code.file }
            }
            Code { code, line, tall }
        }
    }
}

/// A demo of `S`. `state` draws what a step has come to, given its place and a number for this
/// visit to its scene. `children` are the note and links under it.
#[component]
pub(crate) fn Player<S: Script>(
    title: &'static str,
    state: Callback<(Place<S>, u32), Element>,
    children: Element,
) -> Element {
    let controls = use_hook(Controls::<S>::new);
    let Controls {
        place,
        visit,
        motion,
        ..
    } = controls;
    use_context_provider(|| motion);
    demo_motion::use_pace(motion, (place(), visit()));

    // The page arrives before the code that answers a press.
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));

    let now = place();
    let (Some(heading), Some(cue)) = (S::scene(now.scene), now.cue()) else {
        return rsx! {};
    };
    // Code with no line running is out of sight, so the panel leaves with the code it had.
    let mut running = use_hook(|| CopyValue::new((cue.code, cue.line)));
    if cue.line.is_some() {
        running.set((cue.code, cue.line));
    }
    let (code, line) = running();
    let names = (0..).map_while(S::scene).map(|scene| scene.name);
    let summaries = (0..)
        .map_while(S::scene)
        .map(|scene| scene.summary.to_string());

    rsx! {
        section {
            // Nothing fades in until a press, so the page opens on the still.
            class: if (motion.live)() { "demo demo-live" } else { "demo" },
            class: if (motion.held)() { "demo-held" },
            class: if motion.pace() == Speed::Double { "demo-double" },
            "aria-labelledby": "demo-title",
            // A press focuses the demo where the browser doesn't focus the button, as in Safari.
            tabindex: "-1",
            onkeydown: move |event| {
                if !event.modifiers().is_empty() {
                    return;
                }
                if event.key() == Key::ArrowLeft {
                    event.prevent_default();
                    controls.back();
                } else if event.key() == Key::ArrowRight {
                    event.prevent_default();
                    controls.forward();
                }
            },
            h2 { id: "demo-title", "{title}" }
            div { class: "demo-controls",
                div { class: "demo-buttons",
                    StepButton {
                        name: "Step back",
                        path: CHEVRON_LEFT,
                        disabled: !ready(),
                        is_at_end: now.back().is_none(),
                        onclick: move |_| controls.back(),
                    }
                    PlayButton {
                        playing: (motion.playing)(),
                        disabled: !ready(),
                        onclick: move |_| controls.play(),
                    }
                    StepButton {
                        name: "Step forward",
                        path: CHEVRON_RIGHT,
                        disabled: !ready(),
                        is_at_end: now.next().is_none(),
                        onclick: move |_| controls.forward(),
                    }
                    SpeedButton {
                        speed: (motion.speed)(),
                        disabled: !ready(),
                        onclick: move |_| controls.change_speed(),
                    }
                }
                div { class: "demo-scenes",
                    for (i, name) in names.enumerate() {
                        Chip {
                            key: "{name}",
                            selected: i == now.scene,
                            toggle: true,
                            // The kit draws a disabled chip as not selected.
                            disabled: !ready() && i != now.scene,
                            onclick: move |_| controls.open(i),
                            "{name}"
                        }
                    }
                }
            }
            p { class: "demo-summary demo-laid",
                Laid { texts: summaries.collect::<Vec<_>>(), now: heading.summary }
            }
            div { class: "demo-stage",
                if !S::PLACES_CODE {
                    Panel { code, line, lines: tallest::<S>(), tall: None }
                }
                {state.call((now, visit()))}
            }
            {children}
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use dioxus::core::{ScopeId, VirtualDom};

    use super::*;

    static CODE: Excerpt = Excerpt {
        file: "",
        lang: "rust",
        code: "",
    };

    /// Three scenes, of two steps, one and three.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Short {}

    impl Script for Short {
        fn scene(index: usize) -> Option<Heading> {
            (index < 3).then_some(Heading {
                name: "",
                summary: "",
            })
        }

        fn cue(scene: usize, step: usize) -> Option<Cue> {
            (step < *[2, 1, 3].get(scene)?).then_some(Cue {
                code: &CODE,
                line: None,
                moving: EASE,
                reading: 0,
            })
        }
    }

    fn at<S: Script>(scene: usize, step: usize) -> Place<S> {
        Place {
            step,
            ..Place::opening(scene)
        }
    }

    /// Checks that every step of `S` is one back from the step after it, first to last.
    pub(crate) fn assert_back_undoes_forward<S: Script + std::fmt::Debug>() {
        let mut place = Place::<S>::START;
        while let Some(next) = place.next() {
            assert_eq!(next.back(), Some(place), "back from {next:?}");
            place = next;
        }
        assert_eq!(S::scene(place.scene.saturating_add(1)), None);
    }

    #[test]
    fn back_from_a_scene_s_start_is_the_end_of_the_scene_before() {
        assert_eq!(at::<Short>(2, 0).back(), Some(at(1, 0)));
        assert_eq!(at::<Short>(1, 0).back(), Some(at(0, 1)));
    }

    #[test]
    fn forward_from_a_scene_s_end_is_the_start_of_the_next() {
        assert_eq!(at::<Short>(0, 1).next(), Some(at(1, 0)));
        assert_eq!(at::<Short>(1, 0).next(), Some(at(2, 0)));
    }

    #[test]
    fn nothing_is_before_the_first_step_or_after_the_last() {
        assert_eq!(Place::<Short>::START.back(), None);
        assert_eq!(at::<Short>(2, 2).next(), None);
    }

    #[test]
    fn forward_then_back_lands_on_the_same_step() {
        assert_back_undoes_forward::<Short>();
    }

    #[test]
    fn a_step_s_time_is_the_same_wherever_the_speed_changes() {
        // A step of `Short` moves for all of its dwell; this one goes on to be read.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Read {}

        impl Script for Read {
            fn scene(index: usize) -> Option<Heading> {
                Short::scene(index)
            }

            fn cue(scene: usize, step: usize) -> Option<Cue> {
                let cue = Short::cue(scene, step)?;
                Some(Cue {
                    moving: 600,
                    reading: 1000,
                    ..cue
                })
            }
        }

        let place = Place::<Read>::START;
        assert_eq!(place.left(0), (600, 640));
        assert_eq!(place.left(200), (400, 640));
        assert_eq!(place.left(600), (0, 640));
        assert_eq!(place.left(900), (0, 340));
        assert_eq!(place.left(5000), (0, 0));
        for played in 0..=place.dwell() {
            let (motion, rest) = place.left(played);
            assert_eq!(played + motion + rest, place.dwell(), "from {played}");
        }
    }

    /// Runs `test` on a demo of `Short` that was just opened.
    fn with_controls(test: fn(Controls<Short>)) {
        let dom = VirtualDom::new(|| rsx! {});
        dom.in_scope(ScopeId::ROOT, || test(Controls::new()));
    }

    #[test]
    fn a_demo_opens_at_normal_speed() {
        with_controls(|controls| assert_eq!((controls.motion.speed)(), Speed::Normal));
    }

    #[test]
    fn double_speed_stays_on_across_scenes_until_it_is_pressed_again() {
        with_controls(|controls| {
            let speed = controls.motion.speed;
            controls.change_speed();
            for step in 1..=5 {
                controls.forward();
                assert_eq!(speed(), Speed::Double, "after {step} steps");
            }
            controls.back();
            controls.open(1);
            controls.open(0);
            assert_eq!(speed(), Speed::Double, "back in the first scene");
            controls.change_speed();
            assert_eq!(speed(), Speed::Normal);
        });
    }

    #[test]
    fn changing_the_speed_neither_starts_the_demo_nor_moves_it() {
        with_controls(|controls| {
            controls.forward();
            let before = ((controls.place)(), (controls.visit)(), (controls.turn)());
            controls.change_speed();
            let after = ((controls.place)(), (controls.visit)(), (controls.turn)());
            assert_eq!(after, before);
            assert!(!(controls.motion.playing)());
        });
    }

    #[test]
    fn only_playing_moves_at_double_speed() {
        with_controls(|mut controls| {
            controls.change_speed();
            assert_eq!(controls.motion.pace(), Speed::Normal, "before a press");
            controls.motion.playing.set(true);
            assert_eq!(controls.motion.pace(), Speed::Double, "playing");
            controls.forward();
            assert_eq!(controls.motion.pace(), Speed::Normal, "a step by hand");
        });
    }
}
