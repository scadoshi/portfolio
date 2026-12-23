use std::ops::Range;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::{ARROW_DOWN, DockIcon, ExternalArrow, PLAY};
use orangui::{Button, ButtonVariant, Chip};

use crate::components::code_block;
use crate::components::demo_motion::{
    self, Change, Characters, Entrance, Flight, Motion, use_count, use_moves,
};
use crate::components::layers::{Fading, use_layers};
use crate::steller_demo::{self, Excerpt, Read, SCENES, Scene, Stage, Step};

/// The most bytes the buffer shows in full.
const LONGEST: usize = 64;
/// How much of each end of a longer one it shows. The head holds the command up to its value, and
/// ends so that the tail, where the next read docks, starts a row where there are 52 columns.
const HEAD: usize = 37;
const TAIL: usize = 10;
/// How many lines of code a phone shows at once. `--demo-window` in main.css says the same.
const WINDOW: usize = 9;
/// How many rows the buffer's text takes at most, each `--demo-columns` in main.css wide.
const ROWS: usize = 2;
/// How long a step takes to ease in, in milliseconds. `--demo-in` in main.css says the same.
const EASE: u32 = 240;
/// The most characters of a part that fly to its chip.
const FACE: usize = 10;
/// How long after one part the next takes off, when a step finishes two, in milliseconds.
const NEXT_FLIGHT: u32 = 120;
/// The size of a read that fills one of the places in the row of reads: a session's read buffer.
const FULL_READ: usize = 1024;
/// The chevron between two reads, the kit's `CHEVRON_LEFT` turned around.
const CHEVRON_RIGHT: &str = "M9 5l7 7-7 7";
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

    /// How long the step's motion takes at most, in milliseconds. The dwell always outlasts it.
    fn moving(self) -> u32 {
        let stage = SCENES
            .get(self.scene)
            .and_then(|scene| scene.steps.get(self.step))
            .map(|step| step.stage);
        match stage {
            Some(Stage::Arrived) => 1000,
            Some(Stage::Returned | Stage::Settled | Stage::Got(_) | Stage::Replied) => 800,
            Some(Stage::Header | Stage::Part(_)) | None => EASE,
        }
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
            pre { class: "code-content scroll-fade-x",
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

/// What the band does with the characters it is behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// The parser is reading them.
    Reading,
    /// The parser waits here for the next read.
    Waiting,
    /// The parser gave up here.
    Bad,
}

/// The run of characters the parser is on, and what it is doing there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Focus {
    run: Run,
    mark: Mark,
}

/// Which bytes the buffer shows. Reads that join bytes already there keep them on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Filling {
    /// The visit to the scene.
    visit: u32,
    /// The read that found the buffer empty.
    first: usize,
    /// Whether the session has taken the bytes out again.
    is_emptied: bool,
}

/// The buffer on show.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Contents {
    filling: Filling,
    /// The latest read.
    read: usize,
    /// The bytes as text, up to the end that a read replaces when the text is too long to show.
    head: String,
    /// That end; empty when all of the text shows.
    tail: String,
    /// The end the read before this one left, which this one's pushes out of sight.
    pushed: String,
    /// Whether these bytes are being thrown away.
    is_falling: bool,
    focus: Option<Focus>,
}

/// [`shown`] in two pieces: what a later read leaves alone, and the end it replaces.
fn head_and_tail(buffer: &[u8]) -> (String, String) {
    let length = buffer.len();
    if length <= LONGEST {
        return (shown(buffer, 0..length), String::new());
    }
    let tail = length.saturating_sub(TAIL);
    // The gap goes with the head: `shown` puts it on any range that ends past the head.
    let head = format!("{}...", shown(buffer, 0..HEAD));
    (head, shown(buffer, tail..length))
}

/// The buffer at `step`, `visit` being the visit to its scene.
fn contents(reads: &[Read], step: &Step, visit: u32) -> Option<Contents> {
    let read = reads.get(step.read)?;
    let before = reads.get(..step.read).unwrap_or_default();
    let is_settled = matches!(step.stage, Stage::Settled | Stage::Replied);
    let is_emptied = is_settled && read.kept == 0;
    let is_falling = is_emptied && read.is_dropped();
    let (head, tail) = if is_emptied && !is_falling {
        (String::new(), String::new())
    } else {
        head_and_tail(&read.buffer)
    };
    let pushed = before
        .last()
        .map(|last| last.buffer.get(..last.kept).unwrap_or_default())
        .map_or_default(|kept| head_and_tail(kept).1);
    // Falling bytes keep the mark of the one that brought them down.
    let stage = if is_falling {
        Stage::Returned
    } else {
        step.stage
    };
    let mark = match stage {
        Stage::Returned | Stage::Settled if read.is_dropped() => Mark::Bad,
        Stage::Returned | Stage::Settled => Mark::Waiting,
        Stage::Arrived | Stage::Header | Stage::Part(_) | Stage::Got(_) | Stage::Replied => {
            Mark::Reading
        }
    };
    Some(Contents {
        filling: Filling {
            visit,
            first: before
                .iter()
                .rposition(|read| read.kept == 0)
                .map_or(0, |at| at.saturating_add(1)),
            is_emptied,
        },
        read: step.read,
        head,
        tail,
        pushed,
        is_falling,
        focus: run(&read.buffer, read.focus(stage)).map(|run| Focus { run, mark }),
    })
}

/// The buffer's bytes on a panel like the code's, a band behind the ones the parser is on. The
/// panel shakes when the parser gives up.
#[component]
fn Buffer(contents: Contents) -> Element {
    let same_bytes = |old: &Contents, new: &Contents| old.filling == new.filling;
    let is_bad = contents.focus.is_some_and(|focus| focus.mark == Mark::Bad);
    rsx! {
        div {
            class: "code-block layers demo-bytes",
            class: if is_bad { "demo-shake" },
            for layer in use_layers(contents, same_bytes) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    if !layer.value.is_falling {
                        Bands { focus: layer.value.focus }
                    }
                    Bytes { contents: layer.value.clone() }
                }
            }
        }
    }
}

/// The buffer's text, a box for every character.
#[component]
fn Bytes(contents: Contents) -> Element {
    let Contents {
        filling,
        read,
        head,
        tail,
        pushed,
        is_falling,
        focus,
    } = contents;
    let entrance = if is_falling {
        Entrance::Fall
    } else {
        Entrance::Pour
    };
    let bad = focus
        .filter(|focus| focus.mark == Mark::Bad)
        .map(|focus| focus.run.at);
    let first = head.chars().count();
    let total = first.saturating_add(tail.chars().count());
    let is_docking = read > filling.first && !is_falling;
    // One image named by its text, so a screen reader doesn't spell it out.
    let name = (total > 0 && !is_falling).then(|| format!("{head}{tail}"));
    rsx! {
        div {
            class: "demo-bytes-text",
            role: name.is_some().then_some("img"),
            aria_label: name,
            aria_hidden: is_falling.then_some("true"),
            Characters { text: head, first: 0, total, entrance, bad }
            // The key puts a new read's tail on the page as a new element, which docks.
            for read in (!tail.is_empty()).then_some(read) {
                Tail {
                    key: "{read}",
                    text: tail.clone(),
                    pushed: pushed.clone(),
                    first,
                    total,
                    entrance,
                    is_docking,
                    bad,
                }
            }
        }
    }
}

/// The end of a long buffer. A read that joins kept bytes brings it as one block, which docks
/// where the last one was.
#[component]
fn Tail(
    text: String,
    pushed: String,
    first: usize,
    total: usize,
    entrance: Entrance,
    is_docking: bool,
    bad: Option<usize>,
) -> Element {
    let docks = use_moves() && is_docking;
    rsx! {
        span { class: "demo-tail",
            if docks {
                span { class: "demo-pushed", aria_hidden: "true", "{pushed}" }
            }
            span { class: if docks { "demo-dock" },
                Characters {
                    text,
                    first,
                    total,
                    entrance: if is_docking { Entrance::Still } else { entrance },
                    bad,
                }
            }
        }
    }
}

/// The band behind the bytes in `focus`. Every row of text has the whole band, moved to where the
/// row would see it on one long line and clipped to the row, so it slides off the end of one row
/// and onto the start of the next. It pulses while the parser waits.
#[component]
fn Bands(focus: Option<Focus>) -> Element {
    let still_on = |old: &Option<Focus>, new: &Option<Focus>| old.is_some() && new.is_some();
    let is_waiting = |focus: Option<Focus>| focus.is_some_and(|focus| focus.mark == Mark::Waiting);
    rsx! {
        for layer in use_layers(focus, still_on) {
            div {
                key: "{layer.id}",
                class: "{layer.class()} demo-rows",
                class: if is_waiting(layer.value) { "demo-waiting" },
                aria_hidden: "true",
                if let Some(Focus { run: Run { at, len }, .. }) = layer.value {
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
#[derive(Clone, Debug, PartialEq, Eq)]
struct Arrivals {
    visit: u32,
    sizes: Vec<usize>,
    arrived: usize,
}

/// The scene's reads in the order they come, each as wide as its bytes, with a chevron on the way
/// from one to the next.
#[component]
fn Reads(arrivals: Arrivals) -> Element {
    let same_reads = |old: &Arrivals, new: &Arrivals| old.visit == new.visit;
    rsx! {
        dd { class: "layers",
            for layer in use_layers(arrivals, same_reads) {
                div {
                    key: "{layer.id}",
                    class: "{layer.class()} demo-reads",
                    aria_hidden: layer.hidden(),
                    for (i, size) in layer.value.sizes.iter().enumerate() {
                        ReadSize {
                            key: "{i}",
                            size: *size,
                            is_arrived: i < layer.value.arrived,
                            place: i,
                        }
                    }
                }
            }
        }
    }
}

/// One read: its size, on a fill once it has arrived, after the chevron from the read before it.
/// `place` counts the reads before it.
#[component]
fn ReadSize(size: usize, is_arrived: bool, place: usize) -> Element {
    rsx! {
        if place > 0 {
            span { class: "demo-then", class: if !is_arrived { "demo-ahead" },
                DockIcon { path: CHEVRON_RIGHT }
            }
        }
        div {
            class: "layers demo-place",
            style: "--demo-size: calc({size} / {FULL_READ}); --demo-place: {place}",
            for layer in use_layers(is_arrived, PartialEq::eq) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    if layer.value {
                        Packet { size }
                    } else {
                        div { class: "demo-read", "{byte_count(size)}" }
                    }
                }
            }
        }
    }
}

/// A read that has arrived. It slides in from the right end of the row.
#[component]
fn Packet(size: usize) -> Element {
    let moves = use_moves();
    rsx! {
        div {
            class: "demo-read demo-read-in",
            class: if moves { "demo-packet" },
            "{byte_count(size)}"
        }
    }
}

/// The arrow from the reads down into the buffer. It nudges down while a read's bytes pour;
/// `arrival` is that read, and its visit.
#[component]
fn IntoBuffer(arrival: (u32, usize)) -> Element {
    rsx! {
        for (visit, read) in [arrival] {
            Nudge { key: "{visit}-{read}" }
        }
    }
}

/// The arrow for one arrival.
#[component]
fn Nudge() -> Element {
    let moves = use_moves();
    rsx! {
        span { class: "demo-into", class: if moves { "demo-nudge" },
            DockIcon { path: ARROW_DOWN }
        }
    }
}

/// A part the parser has finished.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    /// What its chip says.
    label: String,
    /// The first characters of its payload, as the buffer shows them.
    face: String,
    /// Where those start in the buffer's text.
    at: usize,
}

impl Part {
    fn new(read: &Read, index: usize, bytes: &[u8]) -> Self {
        let range = read.payload(index);
        // The gap in a long buffer isn't bytes, so the part of the payload before it flies.
        let end = if read.buffer.len() > LONGEST && range.start < HEAD {
            range.end.min(HEAD)
        } else {
            range.end
        };
        Self {
            label: payload(bytes),
            face: shown(&read.buffer, range.start..end)
                .chars()
                .take(FACE)
                .collect(),
            at: run(&read.buffer, range).map_or(0, |run| run.at),
        }
    }
}

/// The parts the parser has finished, as chips, each made of its own bytes from the buffer. The
/// step before this one had finished `before` of them.
#[component]
fn Parts(parts: Vec<Part>, before: usize) -> Element {
    let wait = |i: usize| {
        let ahead = u32::try_from(i.saturating_sub(before)).unwrap_or_default();
        ahead.saturating_mul(NEXT_FLIGHT)
    };
    rsx! {
        dd { class: "layers",
            for layer in use_layers(parts, |old, new| new.starts_with(old)) {
                div {
                    key: "{layer.id}",
                    class: "{layer.class()} demo-parts",
                    aria_hidden: layer.hidden(),
                    for (i, part) in layer.value.iter().enumerate() {
                        Flight {
                            key: "{i}",
                            class: "tag tag-fact",
                            source: ".demo-bytes > .layer:not(.layer-out) [data-at='{part.at}']",
                            face: part.face.clone(),
                            label: part.label.clone(),
                            wait: wait(i),
                        }
                    }
                }
            }
        }
    }
}

/// The parser's answer, colored by [`tone`].
#[component]
fn Answer(answer: Option<String>) -> Element {
    rsx! {
        dd { class: "layers demo-text",
            for layer in use_layers(answer, |old, new| old.is_none() && new.is_some()) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    if let Some(answer) = &layer.value {
                        div { class: "{tone(answer)} demo-arrive", "{answer}" }
                    }
                }
            }
        }
    }
}

/// What the client has been sent.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Sent {
    /// The replies, in order.
    replies: Vec<String>,
    /// What the last part's chip says, which an OK is made of.
    value: Option<String>,
}

/// What the client gets, a line each. An error drops in from above. The OK is the last part's
/// chip, come all the way through.
#[component]
fn Replies(sent: Sent) -> Element {
    let continues = |old: &Sent, new: &Sent| new.replies.starts_with(&old.replies);
    rsx! {
        dd { class: "layers demo-text demo-replies",
            for layer in use_layers(sent, continues) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    for (i, reply) in layer.value.replies.iter().enumerate() {
                        div { key: "{i}", class: tone(reply),
                            if let Some(value) = layer.value.value.clone().filter(|_| tone(reply) == "demo-ok") {
                                Flight {
                                    class: "",
                                    face_class: "tag tag-fact",
                                    source: ".demo-parts:not(.layer-out) > .tag:last-child",
                                    face: value,
                                    label: reply.clone(),
                                }
                            } else {
                                div { class: "demo-land", "{reply}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The buffer's label, its bytes counted up as they pour in and down as they go.
#[component]
fn Count(change: Change) -> Element {
    let count = use_count(change);
    rsx! {
        "Buffer, {byte_count(count)}"
    }
}

/// What the bytes have come to at `step`: the reads, the buffer, the parts and the replies.
/// `last` is the step before it in the scene, and `visit` the visit to the scene.
#[component]
fn State(
    reads: Vec<Read>,
    step: &'static Step,
    last: Option<&'static Step>,
    visit: u32,
) -> Element {
    let (Some(read), Some(contents)) = (reads.get(step.read), contents(&reads, step, visit)) else {
        return rsx! {};
    };
    let is_settled = matches!(step.stage, Stage::Settled | Stage::Replied);
    let is_answered = is_settled || step.stage == Stage::Returned;
    let held = read.buffer.len();
    let (from, to) = if is_settled {
        (held, read.kept)
    } else {
        (held.saturating_sub(read.len), held)
    };
    let id = (visit, step.read, is_settled);
    let parts: Vec<Part> = read
        .parts
        .iter()
        .enumerate()
        .take(read.finished(step.stage))
        .map(|(i, (_, bytes))| Part::new(read, i, bytes))
        .collect();
    let before = last
        .filter(|last| last.read == step.read)
        .map_or(0, |last| read.finished(last.stage));
    let replies: Vec<String> = reads
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < step.read || (*i == step.read && step.stage == Stage::Replied))
        .filter_map(|(_, read)| read.reply.clone())
        .collect();
    let value = parts.last().map(|part| part.label.clone());
    rsx! {
        dl { class: "demo-state",
            dt { "Incoming" }
            Reads {
                arrivals: Arrivals {
                    visit,
                    sizes: reads.iter().map(|read| read.len).collect(),
                    arrived: step.read.saturating_add(1),
                },
            }
            dt {
                IntoBuffer { arrival: (visit, step.read) }
                Count { change: Change { from, to, id } }
            }
            dd {
                Buffer { contents }
            }
            Label { text: "Parsed", empty: parts.is_empty() }
            Parts { parts, before }
            Label { text: "Parser returns", empty: !is_answered }
            Answer { answer: is_answered.then(|| read.returned.clone()) }
            Label { text: "Client gets", empty: replies.is_empty() }
            Replies { sent: Sent { replies, value } }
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

    // Counts visits to a scene, each of which starts with its bytes on their way in.
    let mut visit = use_signal(|| 0_u32);
    let mut held = use_signal(|| false);
    // Whether the step that is playing has yet to come to rest.
    let mut moving = use_signal(|| false);
    let mut live = use_signal(|| false);
    use_context_provider(|| Motion { live, held });

    let mut go = move |to: Place| {
        if to.step == 0 {
            visit.set(visit().wrapping_add(1));
        }
        place.set(to);
    };
    let mut stop = move || {
        turn.set(turn().wrapping_add(1));
        live.set(true);
        playing.set(false);
        held.set(false);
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
            go(Place::START);
        } else if !is_resuming {
            go(place().next().unwrap_or(Place::START));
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

    let now = place();
    let Some((scene, step)) = SCENES
        .get(now.scene)
        .and_then(|scene| Some((scene, scene.steps.get(now.step)?)))
    else {
        return rsx! {};
    };
    let last = now
        .step
        .checked_sub(1)
        .and_then(|step| scene.steps.get(step));
    let reads = runs.get(now.scene).cloned().unwrap_or_default();

    rsx! {
        section {
            // Nothing fades in until a press, so the page opens on the still.
            class: if live() { "demo demo-live" } else { "demo" },
            class: if held() { "demo-held" },
            "aria-labelledby": "demo-title",
            h2 { id: "demo-title", "Reading a command" }
            div { class: "demo-controls",
                div { class: "demo-buttons",
                    PlayButton { playing: playing(), onclick: play }
                    Button {
                        variant: ButtonVariant::Action,
                        onclick: move |_| {
                            stop();
                            go(place().next().unwrap_or(Place::START));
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
                                go(Place { scene: i, step: 0 });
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
                State { reads, step, last, visit: visit() }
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
    fn the_two_pieces_of_the_buffer_are_its_text() {
        for read in SCENES.iter().flat_map(Scene::run) {
            let (head, tail) = head_and_tail(&read.buffer);
            assert_eq!(head + &tail, shown(&read.buffer, 0..read.buffer.len()));
        }
    }

    #[test]
    fn a_part_flies_from_the_bytes_it_is_made_of() {
        for read in SCENES.iter().flat_map(Scene::run) {
            let text: Vec<char> = shown(&read.buffer, 0..read.buffer.len()).chars().collect();
            for (i, (_, bytes)) in read.parts.iter().enumerate() {
                let Part { face, at, .. } = Part::new(&read, i, bytes);
                let from: String = text[at..].iter().take(face.chars().count()).collect();
                assert_eq!(from, face);
                assert!(String::from_utf8_lossy(bytes).starts_with(&face), "{face}");
            }
        }
    }

    #[test]
    fn the_band_ends_up_where_the_parser_stopped() {
        let stopped = |scene: &Scene, read: usize| {
            let steps = scene.steps.iter().filter(|step| step.read == read);
            let returned = steps.clone().find(|step| step.stage == Stage::Returned);
            let reads = scene.run();
            let contents = contents(&reads, returned.unwrap(), 0).unwrap();
            let Focus { run, mark } = contents.focus.unwrap();
            let total = (contents.head + &contents.tail).chars().count();
            (run.at, total - run.at - run.len, mark)
        };
        // The first read of the split command ends in its value: the last byte.
        assert_eq!(stopped(&SCENES[1], 0).1, 0);
        assert_eq!(stopped(&SCENES[1], 0).2, Mark::Bad);
        // The digits a length should have start at the second character.
        assert_eq!(stopped(&SCENES[1], 2).0, 1);
        assert_eq!(stopped(&SCENES[1], 2).2, Mark::Bad);
        assert_eq!(stopped(&SCENES[2], 0).0, stopped(&SCENES[1], 0).0);
        assert_eq!(stopped(&SCENES[2], 0).2, Mark::Waiting);
    }

    #[test]
    fn a_step_stays_up_until_its_motion_is_over() {
        let mut place = Some(Place::START);
        while let Some(now) = place {
            assert!(now.moving() < now.dwell(), "{now:?}");
            place = now.next();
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
