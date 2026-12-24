//! The player every demo runs in: play, pause and step back and forward through scenes, with the
//! line of source that is running beside what it does.

use std::marker::PhantomData;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::Chip;
use orangui::icons::{CHEVRON_LEFT, DockIcon, PLAY};

use crate::components::code_block;
use crate::components::demo_motion::{self, Motion};
use crate::components::layers::{Fading, use_layers};
use crate::demo::Excerpt;

/// How many lines of code a phone shows at once. `--demo-window` in main.css says the same.
pub(crate) const WINDOW: usize = 9;
/// How long a step takes to ease in, in milliseconds. `--demo-in` in main.css says the same.
pub(crate) const EASE: u32 = 240;
/// The pause icon, two bars drawn as the kit's icons are.
const PAUSE: &str = "M8 5v14M16 5v14";
/// A chevron pointing right, the kit's `CHEVRON_LEFT` turned around.
pub(crate) const CHEVRON_RIGHT: &str = "M9 5l7 7-7 7";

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
    /// The index of the line that is running.
    pub line: Option<usize>,
    /// How long the step's motion takes at most, in milliseconds. The dwell always outlasts it.
    pub moving: u32,
    /// How long the step takes to read, in milliseconds.
    pub reading: u32,
}

/// A demo's scenes and steps, each counted from 0.
pub(crate) trait Script: Copy + PartialEq + 'static {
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

/// A function on show and its running line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Running {
    code: &'static Excerpt,
    line: Option<usize>,
}

/// The code on show, a band behind the running line. Within a function the band slides; another
/// function fades in with its own band already in place, scrolled to its start.
#[component]
fn Code(code: &'static Excerpt, line: Option<usize>) -> Element {
    let same_function = |old: &Running, new: &Running| old.code == new.code;
    rsx! {
        div { class: "code-block layers",
            for layer in use_layers(Running { code, line }, same_function) {
                Function {
                    key: "{layer.id}",
                    class: layer.class(),
                    hidden: layer.hidden(),
                    running: layer.value,
                }
            }
        }
    }
}

/// One function in the code's box.
#[component]
fn Function(class: &'static str, hidden: Option<&'static str>, running: Running) -> Element {
    let Running { code, line } = running;
    let html = code_block::highlighted(code.code);
    let mut marked = html.map(|html| html.split('\n'));
    let mut lines = Vec::new();
    for (i, plain) in code.code.lines().enumerate() {
        lines.push((i, marked.as_mut().and_then(Iterator::next), plain));
    }
    let at = line.unwrap_or_default();
    let above = window_start(at, lines.len());
    let below = lines.len().saturating_sub(above.saturating_add(WINDOW));
    rsx! {
        div {
            class: "{class} demo-function",
            aria_hidden: hidden,
            style: "--demo-line: {at}; --demo-above: {above}; --demo-below: {below}",
            pre {
                class: "code-content scroll-fade-x",
                // It only takes focus where it scrolls, and there the arrow keys scroll it.
                onkeydown: |event| event.stop_propagation(),
                code { class: "language-{code.lang}",
                    if line.is_some() {
                        span { class: "demo-band" }
                    }
                    for (i, html, plain) in lines {
                        span {
                            key: "{i}",
                            class: "demo-line",
                            class: if line == Some(i) { "demo-lit" },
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

/// A demo of `S`. `state` draws what a step has come to, given its place and a number for this
/// visit to its scene. `children` are the note and links under it.
#[component]
pub(crate) fn Player<S: Script>(
    title: &'static str,
    state: Callback<(Place<S>, u32), Element>,
    children: Element,
) -> Element {
    let mut place = use_signal(|| Place::<S>::START);
    let mut playing = use_signal(|| false);
    // Counts presses, so a playing loop that a later press replaced knows to stop.
    let mut turn = use_signal(|| 0_u32);

    // Counts visits to a scene, each of which starts with its bytes on their way in.
    let mut visit = use_signal(|| 0_u32);
    let mut held = use_signal(|| false);
    // Whether the step that is playing has yet to come to rest.
    let mut moving = use_signal(|| false);
    let mut live = use_signal(|| false);
    let mut rewound = use_signal(|| false);
    use_context_provider(|| Motion {
        live,
        held,
        rewound,
    });

    let mut go = move |to: Place<S>| {
        if to.step == 0 {
            visit.set(visit().wrapping_add(1));
        }
        rewound.set(false);
        place.set(to);
    };
    let mut stop = move || {
        turn.set(turn().wrapping_add(1));
        live.set(true);
        playing.set(false);
        held.set(false);
    };
    let mut forward = move || {
        if let Some(next) = place().next() {
            stop();
            go(next);
        }
    };
    let mut back = move || {
        let now = place();
        if let Some(last) = now.back() {
            stop();
            if last.scene != now.scene {
                visit.set(visit().wrapping_add(1));
            }
            rewound.set(true);
            place.set(last);
        }
    };
    let play = move |_| {
        if playing() {
            stop();
            held.set(true);
            return;
        }
        let is_first = turn() == 0;
        let is_resuming = held() && moving();
        stop();
        let mine = turn();
        playing.set(true);
        // The press shows something at once: the rest of a motion a pause stopped, the still's
        // bytes on their way in, or the next step.
        if is_first && !demo_motion::is_reduced() {
            go(Place::<S>::START);
        } else if !is_resuming {
            go(place().next().unwrap_or(Place::<S>::START));
        }
        spawn(async move {
            loop {
                let now = place();
                moving.set(true);
                TimeoutFuture::new(now.moving()).await;
                if turn() != mine {
                    return;
                }
                moving.set(false);
                TimeoutFuture::new(now.dwell().saturating_sub(now.moving())).await;
                if turn() != mine {
                    return;
                }
                let Some(next) = now.next() else {
                    playing.set(false);
                    return;
                };
                go(next);
            }
        });
    };

    // The page arrives before the code that answers a press.
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));

    let now = place();
    let (Some(heading), Some(cue)) = (S::scene(now.scene), now.cue()) else {
        return rsx! {};
    };
    let names = (0..).map_while(S::scene).map(|scene| scene.name);

    rsx! {
        section {
            // Nothing fades in until a press, so the page opens on the still.
            class: if live() { "demo demo-live" } else { "demo" },
            class: if held() { "demo-held" },
            "aria-labelledby": "demo-title",
            // A press focuses the demo where the browser doesn't focus the button, as in Safari.
            tabindex: "-1",
            onkeydown: move |event| {
                if !event.modifiers().is_empty() {
                    return;
                }
                if event.key() == Key::ArrowLeft {
                    event.prevent_default();
                    back();
                } else if event.key() == Key::ArrowRight {
                    event.prevent_default();
                    forward();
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
                        onclick: move |_| back(),
                    }
                    PlayButton { playing: playing(), disabled: !ready(), onclick: play }
                    StepButton {
                        name: "Step forward",
                        path: CHEVRON_RIGHT,
                        disabled: !ready(),
                        is_at_end: now.next().is_none(),
                        onclick: move |_| forward(),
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
                            onclick: move |_| {
                                stop();
                                go(Place::opening(i));
                            },
                            "{name}"
                        }
                    }
                }
            }
            p { class: "demo-summary",
                Fading { text: heading.summary }
            }
            div { class: "demo-stage",
                div { class: "demo-code", style: "--demo-lines: {tallest::<S>()}",
                    div { class: "demo-file",
                        Fading { text: cue.code.file }
                    }
                    Code { code: cue.code, line: cue.line }
                }
                {state.call((now, visit()))}
            }
            {children}
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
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
}
