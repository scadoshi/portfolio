use std::ops::Range;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::{DockIcon, ExternalArrow, PLAY};
use orangui::{Button, ButtonVariant, Chip};

use crate::components::code_block;
use crate::components::layers::{Fading, use_layers};
use crate::steller_demo::{self, Excerpt, Read, SCENES, Scene, Stage, Step};

/// The most bytes the buffer shows in full.
const LONGEST: usize = 64;
/// How much of each end of a longer one it shows. The head holds the command up to its value, and
/// the two fit the text's [`ROWS`].
const HEAD: usize = 36;
const TAIL: usize = 10;
/// How many lines of code a phone shows at once. `--demo-window` in main.css says the same.
const WINDOW: usize = 9;
/// How many rows the buffer's text takes at most, each `--demo-columns` in main.css wide.
const ROWS: usize = 2;
/// How long a step takes to ease in, in milliseconds. `--demo-in` in main.css says the same.
const EASE: u32 = 240;
/// The pause icon, two bars drawn as the kit's icons are.
const PAUSE: &str = "M8 5v14M16 5v14";

/// A place in the demo: a scene and a step in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    scene: usize,
    step: usize,
}

impl Place {
    const START: Self = Self { scene: 0, step: 0 };

    /// The next step, or the next scene's first; `None` after the last scene's last.
    fn next(self) -> Option<Self> {
        let step = self.step.saturating_add(1);
        if SCENES.get(self.scene)?.steps.get(step).is_some() {
            return Some(Self { step, ..self });
        }
        let scene = self.scene.saturating_add(1);
        SCENES.get(scene).map(|_| Self { scene, step: 0 })
    }

    /// How long the step stays up while playing, in milliseconds: the time to ease in, then the
    /// time to read it.
    fn dwell(self) -> u32 {
        self.reading().saturating_add(EASE)
    }

    /// How long the step takes to read, in milliseconds. A scene's opening, which has a new
    /// summary, and the outcomes take longest.
    fn reading(self) -> u32 {
        if self.step == 0 {
            return 3000;
        }
        let stage = SCENES
            .get(self.scene)
            .and_then(|scene| scene.steps.get(self.step))
            .map(|step| step.stage);
        match stage {
            Some(Stage::Replied) => 2800,
            Some(Stage::Returned | Stage::Settled) => 1800,
            Some(Stage::Arrived) => 1300,
            Some(Stage::Header | Stage::Part(_) | Stage::Got(_)) | None => 1000,
        }
    }
}

/// Bytes as text, with line breaks spelled out.
fn wire(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .replace('\r', "\\r")
        .replace('\n', "\\n")
}

/// The bytes of `buffer` in `range` as text. A long buffer always loses the same middle, so its
/// text holds still while the range moves over it.
fn shown(buffer: &[u8], range: Range<usize>) -> String {
    let part = |from: usize, to: usize| {
        let (from, to) = (range.start.max(from), range.end.min(to));
        wire(buffer.get(from..to).unwrap_or_default())
    };
    let length = buffer.len();
    if length <= LONGEST {
        return part(0, length);
    }
    let tail = length.saturating_sub(TAIL);
    let gap = if range.start < tail && range.end > HEAD {
        "..."
    } else {
        ""
    };
    format!("{}{gap}{}", part(0, HEAD), part(tail, length))
}

/// A count of bytes: "1 byte", "1,024 bytes".
fn byte_count(count: usize) -> String {
    let unit = if count == 1 { "byte" } else { "bytes" };
    let count = orangui::with_separators(u64::try_from(count).unwrap_or(u64::MAX));
    format!("{count} {unit}")
}

/// A part's payload as its chip shows it: the text, or its size when it is long.
fn payload(bytes: &[u8]) -> String {
    if bytes.len() > LONGEST {
        byte_count(bytes.len())
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// The first of the [`WINDOW`] lines a phone shows of a `lines` long function, keeping `line` near
/// the middle.
fn window_start(line: usize, lines: usize) -> usize {
    line.saturating_sub(WINDOW / 2)
        .min(lines.saturating_sub(WINDOW))
}

/// The class that colors an answer: an error, a finished command, or neither.
fn tone(answer: &str) -> &'static str {
    match answer {
        "Incomplete" => "",
        "Frame" | "+OK" => "demo-ok",
        _ => "demo-error",
    }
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
            pre { class: "code-content",
                code { class: "language-{code.lang}",
                    if line.is_some() {
                        span { class: "demo-band" }
                    }
                    for (i, html, plain) in lines {
                        span { key: "{i}", class: "demo-line",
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

/// Where a run of characters sits in the buffer's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    at: usize,
    len: usize,
}

/// The characters of [`shown`] that stand for the bytes in `focus`; `None` when it has none.
fn run(buffer: &[u8], focus: Range<usize>) -> Option<Run> {
    let count = |range| shown(buffer, range).chars().count();
    let at = count(0..focus.start);
    let len = count(focus);
    (len > 0).then_some(Run { at, len })
}

/// The buffer's bytes on a panel like the code's, a band behind the ones the parser is on.
#[component]
fn Buffer(text: String, focus: Option<Run>) -> Element {
    let same_text = |old: &(String, Option<Run>), new: &(String, Option<Run>)| old.0 == new.0;
    rsx! {
        div { class: "code-block layers demo-bytes",
            for layer in use_layers((text, focus), same_text) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    Bands { focus: layer.value.1 }
                    div { class: "demo-bytes-text", "{layer.value.0}" }
                }
            }
        }
    }
}

/// The band behind the bytes in `focus`. Every row of text has the whole band, moved to where the
/// row would see it on one long line and clipped to the row, so it slides off the end of one row
/// and onto the start of the next.
#[component]
fn Bands(focus: Option<Run>) -> Element {
    let still_on = |old: &Option<Run>, new: &Option<Run>| old.is_some() && new.is_some();
    rsx! {
        for layer in use_layers(focus, still_on) {
            div {
                key: "{layer.id}",
                class: "{layer.class()} demo-rows",
                aria_hidden: "true",
                if let Some(Run { at, len }) = layer.value {
                    for row in 0..ROWS {
                        div {
                            key: "{row}",
                            class: "demo-row",
                            style: "--demo-at: {at}; --demo-len: {len}; --demo-row: {row}",
                        }
                    }
                }
            }
        }
    }
}

/// A row's label, out of sight while the row is empty but keeping its room.
#[component]
fn Label(text: &'static str, empty: bool) -> Element {
    rsx! {
        dt { class: if empty { "demo-label demo-empty" } else { "demo-label" }, "{text}" }
    }
}

/// The scene's reads and how many of them have arrived.
#[component]
fn Reads(sizes: Vec<usize>, arrived: usize) -> Element {
    let same_reads = |old: &(Vec<usize>, usize), new: &(Vec<usize>, usize)| old.0 == new.0;
    rsx! {
        dd { class: "layers",
            for layer in use_layers((sizes, arrived), same_reads) {
                div {
                    key: "{layer.id}",
                    class: "{layer.class()} demo-reads",
                    aria_hidden: layer.hidden(),
                    for (i, size) in layer.value.0.iter().enumerate() {
                        ReadSize { key: "{i}", size: *size, arrived: i < layer.value.1 }
                    }
                }
            }
        }
    }
}

/// One read: its size, on a fill once it has arrived.
#[component]
fn ReadSize(size: usize, arrived: bool) -> Element {
    rsx! {
        div { class: "layers",
            for layer in use_layers(arrived, PartialEq::eq) {
                span {
                    key: "{layer.id}",
                    class: "{layer.class()} demo-read",
                    class: if layer.value { "demo-read-in" },
                    aria_hidden: layer.hidden(),
                    "{byte_count(size)}"
                }
            }
        }
    }
}

/// The parts the parser has finished, as chips.
#[component]
fn Parts(parts: Vec<String>) -> Element {
    rsx! {
        dd { class: "layers",
            for layer in use_layers(parts, |old, new| new.starts_with(old)) {
                div {
                    key: "{layer.id}",
                    class: "{layer.class()} demo-parts",
                    aria_hidden: layer.hidden(),
                    for (i, part) in layer.value.iter().enumerate() {
                        span { key: "{i}", class: "tag tag-fact demo-arrive", "{part}" }
                    }
                }
            }
        }
    }
}

/// Answers a line each, colored by [`tone`].
#[component]
fn Answers(answers: Vec<String>, #[props(default)] class: &'static str) -> Element {
    rsx! {
        dd { class: "layers demo-text {class}",
            for layer in use_layers(answers, |old, new| new.starts_with(old)) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    for (i, answer) in layer.value.iter().enumerate() {
                        div { key: "{i}", class: "{tone(answer)} demo-arrive", "{answer}" }
                    }
                }
            }
        }
    }
}

/// What the bytes have come to at `step`: the reads, the buffer, the parts and the replies.
#[component]
fn State(reads: Vec<Read>, step: &'static Step) -> Element {
    let Some(read) = reads.get(step.read) else {
        return rsx! {};
    };
    let settled = matches!(step.stage, Stage::Settled | Stage::Replied);
    let answered = settled || step.stage == Stage::Returned;
    let held = if settled {
        read.kept
    } else {
        read.buffer.len()
    };
    let bytes = read.buffer.get(..held).unwrap_or_default();
    let parts: Vec<String> = read
        .parts
        .iter()
        .take(read.finished(step.stage))
        .map(|(_, bytes)| payload(bytes))
        .collect();
    let returned: Vec<String> = answered
        .then(|| read.returned.clone())
        .into_iter()
        .collect();
    let replies: Vec<String> = reads
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < step.read || (*i == step.read && step.stage == Stage::Replied))
        .filter_map(|(_, read)| read.reply.clone())
        .collect();
    rsx! {
        dl { class: "demo-state",
            dt { "Reads" }
            Reads {
                sizes: reads.iter().map(|read| read.len).collect::<Vec<usize>>(),
                arrived: step.read.saturating_add(1),
            }
            dt {
                "Buffer, "
                Fading { text: byte_count(held) }
            }
            dd {
                Buffer { text: shown(bytes, 0..held), focus: run(bytes, read.focus(step.stage)) }
            }
            Label { text: "Parsed", empty: parts.is_empty() }
            Parts { parts }
            Label { text: "Parser returns", empty: !answered }
            Answers { answers: returned }
            Label { text: "Client gets", empty: replies.is_empty() }
            Answers { answers: replies, class: "demo-replies" }
        }
    }
}

/// The button that plays and pauses: the icon for what a press does.
#[component]
fn PlayButton(playing: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let name = if playing { "Pause" } else { "Play" };
    rsx! {
        button {
            class: "btn-action btn-icon",
            r#type: "button",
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

/// Steller reading three commands, a line of its source at a time. The bytes, errors and replies
/// come from Steller itself, run here when the page renders.
#[component]
pub(crate) fn StellerDemo() -> Element {
    let runs: Vec<Vec<Read>> = use_hook(|| SCENES.iter().map(Scene::run).collect());
    let mut place = use_signal(|| Place::START);
    let mut playing = use_signal(|| false);
    // Counts presses, so a playing loop that a later press replaced knows to stop.
    let mut turn = use_signal(|| 0_u32);

    let mut stop = move || {
        turn.set(turn().wrapping_add(1));
        playing.set(false);
    };
    let play = move |_| {
        if playing() {
            stop();
            return;
        }
        turn.set(turn().wrapping_add(1));
        let mine = turn();
        playing.set(true);
        // From the end, or a scene's still first step, the press shows something at once.
        place.set(place().next().unwrap_or(Place::START));
        spawn(async move {
            loop {
                TimeoutFuture::new(place().dwell()).await;
                if turn() != mine {
                    return;
                }
                let Some(next) = place().next() else {
                    playing.set(false);
                    return;
                };
                place.set(next);
            }
        });
    };

    let now = place();
    let Some((scene, step)) = SCENES
        .get(now.scene)
        .and_then(|scene| Some((scene, scene.steps.get(now.step)?)))
    else {
        return rsx! {};
    };
    let reads = runs.get(now.scene).cloned().unwrap_or_default();

    rsx! {
        section {
            // Nothing fades in until a press, so the page opens on the still.
            class: if turn() == 0 { "demo" } else { "demo demo-live" },
            "aria-labelledby": "demo-title",
            h2 { id: "demo-title", "Reading a command" }
            div { class: "demo-controls",
                div { class: "demo-buttons",
                    PlayButton { playing: playing(), onclick: play }
                    Button {
                        variant: ButtonVariant::Action,
                        onclick: move |_| {
                            stop();
                            place.set(place().next().unwrap_or(Place::START));
                        },
                        "Step"
                    }
                }
                div { class: "demo-scenes",
                    for (i, scene) in SCENES.iter().enumerate() {
                        Chip {
                            key: "{scene.name}",
                            selected: i == now.scene,
                            toggle: true,
                            onclick: move |_| {
                                stop();
                                place.set(Place { scene: i, step: 0 });
                            },
                            "{scene.name}"
                        }
                    }
                }
            }
            p { class: "demo-summary",
                Fading { text: scene.summary }
            }
            div { class: "demo-stage",
                div { class: "demo-code", style: "--demo-lines: {steller_demo::tallest()}",
                    div { class: "demo-file",
                        Fading { text: step.code.file }
                    }
                    Code { code: step.code, line: step.code.line(step.line, step.nth) }
                }
                State { reads, step }
            }
            p { class: "demo-note",
                "Steller's real parser, before and after the fix, running in your browser. The bytes come from memory instead of a socket."
            }
            div { class: "link-row",
                a {
                    class: "panel-action",
                    href: "https://github.com/scadoshi/steller/commit/8dfbcf1",
                    "The fix"
                    ExternalArrow {}
                }
                a {
                    class: "panel-action",
                    href: "https://github.com/scadoshi/steller/blob/e3798455f51f9316f456ba8e5e2c41ba39898798/src/lib/resp/frame.rs",
                    "frame.rs"
                    ExternalArrow {}
                }
                a {
                    class: "panel-action",
                    href: "https://github.com/scadoshi/steller/blob/e3798455f51f9316f456ba8e5e2c41ba39898798/src/lib/inbound/session.rs",
                    "session.rs"
                    ExternalArrow {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_goes_through_every_scene_and_stops_at_the_end() {
        let mut place = Place::START;
        let mut seen = 1;
        while let Some(next) = place.next() {
            place = next;
            seen += 1;
        }
        let steps: usize = SCENES.iter().map(|scene| scene.steps.len()).sum();
        assert_eq!(seen, steps);
        assert_eq!(place.scene, SCENES.len() - 1);
    }

    #[test]
    fn the_buffer_reads_the_same_wherever_the_highlight_is() {
        for read in SCENES.iter().flat_map(Scene::run) {
            let length = read.buffer.len();
            let whole = shown(&read.buffer, 0..length);
            for stage in [
                Stage::Header,
                Stage::Part(0),
                Stage::Part(1),
                Stage::Part(2),
            ] {
                let Range { start, end } = read.focus(stage);
                let split = [0..start, start..end, end..length]
                    .map(|range| shown(&read.buffer, range))
                    .concat();
                assert_eq!(split, whole, "{stage:?}");
            }
        }
    }

    #[test]
    fn the_running_line_is_in_the_part_of_the_code_a_phone_shows() {
        for step in SCENES.iter().flat_map(|scene| scene.steps) {
            let line = step.code.line(step.line, step.nth).unwrap();
            let start = window_start(line, step.code.code.lines().count());
            assert!((start..start + WINDOW).contains(&line), "{}", step.line);
        }
    }

    #[test]
    fn the_band_covers_the_bytes_the_parser_is_on() {
        for read in SCENES.iter().flat_map(Scene::run) {
            let text: Vec<char> = shown(&read.buffer, 0..read.buffer.len()).chars().collect();
            assert!(text.len() <= ROWS * 35, "{} characters", text.len());
            for stage in [Stage::Header, Stage::Part(0), Stage::Got(1), Stage::Part(2)] {
                let focus = read.focus(stage);
                let Some(Run { at, len }) = run(&read.buffer, focus.clone()) else {
                    assert!(focus.is_empty(), "{stage:?} has bytes and no band");
                    continue;
                };
                let lit: String = text[at..at + len].iter().collect();
                assert_eq!(lit, shown(&read.buffer, focus), "{stage:?}");
            }
        }
    }

    #[test]
    fn a_long_buffer_keeps_both_ends() {
        let long = [b"$3040\r\n".as_slice(), &[b'x'; 3040], b"\r\n"].concat();
        let text = shown(&long, 0..long.len());
        assert!(text.starts_with(r"$3040\r\nxxx"), "{text}");
        assert!(text.ends_with(r"...xxxxxxxx\r\n"), "{text}");
    }
}
