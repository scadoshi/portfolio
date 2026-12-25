use std::ops::Range;

use dioxus::prelude::*;
use orangui::icons::{ARROW_DOWN, DockIcon, ExternalArrow};

use crate::components::demo_motion::{
    Arrow, Change, Characters, Entrance, Flight, byte_count, use_count, use_moves,
};
use crate::components::demo_player::{
    self, CHEVRON_RIGHT, Cue, EASE, Heading, Label, Player, Script,
};
#[cfg(test)]
use crate::components::demo_player::{WINDOW, window_start};
use crate::components::layers::use_layers;
use crate::steller_demo::{Read, SCENES, Scene, Stage, Step};

/// The most bytes the buffer shows in full.
const LONGEST: usize = 64;
/// How much of each end of a longer one it shows. The head holds the command up to its value, and
/// ends so that the tail, where the next read docks, starts a row where there are 52 columns.
const HEAD: usize = 37;
const TAIL: usize = 10;
/// How many bytes of a long payload its chip shows: the word the last scene's value repeats.
const OPENING: usize = "rodimus".len();
/// How many rows the buffer's text takes at most, each `--demo-columns` in main.css wide.
const ROWS: usize = 2;
/// The most characters of a part that fly to its chip.
const FACE: usize = 10;
/// How long after one part the next takes off, when a step finishes two, in milliseconds.
const NEXT_FLIGHT: u32 = 120;
/// The size of a read that fills one of the places in the row of reads: a session's read buffer.
const FULL_READ: usize = 1024;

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

/// A part's payload as its chip shows it: the text, or how it opens when it is long.
fn payload(bytes: &[u8]) -> String {
    if bytes.len() > LONGEST {
        let opening = bytes.get(..OPENING).unwrap_or(bytes);
        format!("{}...", String::from_utf8_lossy(opening))
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// The class that colors an answer: an error, a finished command, or neither.
fn tone(answer: &str) -> &'static str {
    match answer {
        "Incomplete" => "",
        "Frame" | "+OK" => "demo-ok",
        _ => "demo-error",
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

/// What the panel draws for `now` after `last`. Bytes fall only from where they stood. A step back
/// to thrown away bytes finds others there, or none, and shows the empty buffer instead.
fn after(last: Option<&Contents>, now: Contents) -> Contents {
    let stood = last.is_some_and(|last| last.head == now.head && last.tail == now.tail);
    if !now.is_falling || stood {
        return now;
    }
    Contents {
        head: String::new(),
        tail: String::new(),
        is_falling: false,
        focus: None,
        ..now
    }
}

/// The buffer's bytes on a panel like the code's, a band behind the ones the parser is on. The
/// panel shakes when the parser gives up.
#[component]
fn Buffer(contents: Contents) -> Element {
    let mut last = use_hook(|| CopyValue::new(None));
    let contents = after(last.read().as_ref(), contents);
    last.set(Some(contents.clone()));
    // A step back to an earlier read has fewer bytes, which fade in over the ones there were.
    let same_bytes =
        |old: &Contents, new: &Contents| old.filling == new.filling && old.read <= new.read;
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

/// The parser's answer in a tile, colored by [`tone`].
#[component]
fn Answer(answer: Option<String>) -> Element {
    rsx! {
        dd { class: "layers demo-text",
            for layer in use_layers(answer, |old, new| old.is_none() && new.is_some()) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    if let Some(answer) = &layer.value {
                        div { class: "demo-answer {tone(answer)} demo-arrive", "{answer}" }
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

/// What the client gets, a tile each. An error drops in from above. The OK is the last part's
/// chip, come all the way through.
#[component]
fn Replies(sent: Sent) -> Element {
    let continues = |old: &Sent, new: &Sent| new.replies.starts_with(&old.replies);
    rsx! {
        dd { class: "layers demo-text demo-replies",
            for layer in use_layers(sent, continues) {
                div { key: "{layer.id}", class: layer.class(), aria_hidden: layer.hidden(),
                    for (i, reply) in layer.value.replies.iter().enumerate() {
                        if let Some(value) = layer.value.value.clone().filter(|_| tone(reply) == "demo-ok") {
                            div { key: "{i}", class: "demo-answer {tone(reply)}",
                                Flight {
                                    class: "",
                                    face_class: "tag tag-fact",
                                    source: ".demo-parts:not(.layer-out) > .tag:last-child",
                                    face: value,
                                    label: reply.clone(),
                                }
                            }
                        } else {
                            Landing { key: "{i}", reply: reply.clone() }
                        }
                    }
                }
            }
        }
    }
}

/// An error the client gets, which drops in from above.
#[component]
fn Landing(reply: String) -> Element {
    let moves = use_moves();
    rsx! {
        div { class: "demo-answer {tone(&reply)}", class: if moves { "demo-land" }, "{reply}" }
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
                Arrow { path: ARROW_DOWN }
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

/// The Steller page's demo, as the player asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Steller {}

impl Script for Steller {
    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| Heading {
            name: scene.name,
            summary: scene.summary,
        })
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let now = SCENES.get(scene)?.steps.get(step)?;
        // A scene's opening, which has a new summary, and the outcomes take longest to read.
        let reading = match now.stage {
            _ if step == 0 => 3000,
            Stage::Replied => 2800,
            Stage::Returned | Stage::Settled => 1800,
            Stage::Arrived => 1300,
            Stage::Header | Stage::Part(_) | Stage::Got(_) => 1000,
        };
        let moving = match now.stage {
            Stage::Arrived => 1000,
            Stage::Returned | Stage::Settled | Stage::Got(_) | Stage::Replied => 800,
            Stage::Header | Stage::Part(_) => EASE,
        };
        Some(Cue {
            code: now.code,
            line: now.code.line(now.line, now.nth),
            moving,
            reading,
        })
    }
}

/// A place in this demo.
type Place = demo_player::Place<Steller>;

/// Steller reading three commands, a line of its source at a time. The bytes, errors and replies
/// come from Steller itself, run here when the page renders.
#[component]
pub(crate) fn StellerDemo() -> Element {
    let runs: Vec<Vec<Read>> = use_hook(|| SCENES.iter().map(Scene::run).collect());
    let state = use_callback(move |(now, visit): (Place, u32)| {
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
            State { reads, step, last, visit }
        }
    });
    rsx! {
        Player::<Steller> { title: "Reading a command", state,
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
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Steller>();
    }

    #[test]
    fn bytes_fall_only_from_where_they_stood() {
        let scene_steps = SCENES.iter().map(|scene| (scene.run(), &scene.steps));
        let mut falls = 0;
        for (reads, steps) in scene_steps {
            let drawn: Vec<_> = steps
                .iter()
                .filter_map(|step| contents(&reads, step, 0))
                .collect();
            for (i, now) in drawn.iter().enumerate().filter(|(_, now)| now.is_falling) {
                let forward = after(i.checked_sub(1).and_then(|i| drawn.get(i)), now.clone());
                assert_eq!(&forward, now, "step {i} forward");
                falls += 1;
                if let Some(next) = drawn.get(i + 1).filter(|next| !next.is_falling) {
                    let back = after(Some(next), now.clone());
                    assert!(back.head.is_empty() && !back.is_falling, "step {i} back");
                    assert_eq!(after(Some(&back), now.clone()), back, "step {i} once empty");
                }
            }
        }
        assert!(falls > 0, "some bytes fall");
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
    fn a_long_value_is_named_in_its_chip() {
        let [.., fix] = &SCENES;
        let value = fix.run().last().and_then(|read| read.parts.last().cloned());
        let shown = value.map(|(_, bytes)| payload(&bytes));
        assert_eq!(shown.as_deref(), Some("rodimus..."));
    }

    #[test]
    fn a_long_buffer_keeps_both_ends() {
        let long = [b"$3040\r\n".as_slice(), &[b'x'; 3040], b"\r\n"].concat();
        let text = shown(&long, 0..long.len());
        assert!(text.starts_with(r"$3040\r\nxxx"), "{text}");
        assert!(text.ends_with(r"...xxxxxxxx\r\n"), "{text}");
    }
}
