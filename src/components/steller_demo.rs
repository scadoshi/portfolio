use std::ops::Range;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::ExternalArrow;
use orangui::{Button, ButtonVariant, Chip};

use crate::components::code_block;
use crate::steller_demo::{self, Excerpt, Read, SCENES, Scene, Stage, Step};

/// The most bytes the buffer shows in full.
const LONGEST: usize = 64;
/// How much of each end of a longer one it shows. The head holds the command up to its value.
const HEAD: usize = 44;
const TAIL: usize = 10;
/// How many lines of code a phone shows at once. `--demo-window` in main.css says the same.
const WINDOW: usize = 9;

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

    /// How long the step stays up while playing, in milliseconds. A scene's opening, which has a
    /// new summary to read, and the outcomes stay longest.
    fn dwell(self) -> u32 {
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

/// The code on show, with the running line lit.
#[component]
fn Code(code: &'static Excerpt, line: Option<usize>) -> Element {
    let html = code_block::highlighted(code.code);
    let mut marked = html.map(|html| html.split('\n'));
    let mut lines = Vec::new();
    for (i, plain) in code.code.lines().enumerate() {
        lines.push((i, marked.as_mut().and_then(Iterator::next), plain));
    }
    let above = window_start(line.unwrap_or_default(), lines.len());
    let below = lines.len().saturating_sub(above.saturating_add(WINDOW));
    rsx! {
        pre { class: "code-content", style: "--demo-above: {above}; --demo-below: {below}",
            code { class: "language-{code.lang}",
                for (i, html, plain) in lines {
                    span {
                        key: "{i}",
                        class: if line == Some(i) { "demo-line demo-line-now" } else { "demo-line" },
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

/// The buffer's bytes, the ones the parser is on lit.
#[component]
fn Buffer(bytes: Vec<u8>, focus: Range<usize>) -> Element {
    let focus = if focus.is_empty() { 0..0 } else { focus };
    let before = shown(&bytes, 0..focus.start);
    let on = shown(&bytes, focus.clone());
    let after = shown(&bytes, focus.end..bytes.len());
    rsx! {
        div { class: "demo-bytes",
            "{before}"
            if !on.is_empty() {
                span { class: "demo-bytes-now", "{on}" }
            }
            "{after}"
        }
    }
}

/// The class of a row's label, which stays out of sight, keeping its room, while the row is empty.
fn label(empty: bool) -> Option<&'static str> {
    empty.then_some("demo-empty")
}

/// What the bytes have come to at `step`: the reads, the buffer, the parts and the replies.
#[component]
fn State(reads: Vec<Read>, step: &'static Step) -> Element {
    let Some(read) = reads.get(step.read).cloned() else {
        return rsx! {};
    };
    let settled = matches!(step.stage, Stage::Settled | Stage::Replied);
    let answered = settled || step.stage == Stage::Returned;
    let held = if settled {
        read.kept
    } else {
        read.buffer.len()
    };
    let bytes = read.buffer.get(..held).unwrap_or_default().to_vec();
    let parts: Vec<String> = read
        .parts
        .iter()
        .take(read.finished(step.stage))
        .map(|(_, bytes)| payload(bytes))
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
            dd { class: "demo-reads",
                for (i, read) in reads.iter().enumerate() {
                    span {
                        key: "{i}",
                        class: if i <= step.read { "demo-read demo-read-in" } else { "demo-read" },
                        "{byte_count(read.len)}"
                    }
                }
            }
            dt { "Buffer, {byte_count(held)}" }
            dd { Buffer { bytes, focus: read.focus(step.stage) } }
            dt { class: label(parts.is_empty()), "Parsed" }
            dd { class: "demo-parts",
                for (i, part) in parts.iter().enumerate() {
                    span { key: "{i}", class: "tag tag-fact", "{part}" }
                }
            }
            dt { class: label(!answered), "Parser returns" }
            dd { class: "demo-text",
                if answered {
                    span { class: tone(&read.returned), "{read.returned}" }
                }
            }
            dt { class: label(replies.is_empty()), "Client gets" }
            dd { class: "demo-text demo-replies",
                for (i, reply) in replies.iter().enumerate() {
                    div { key: "{i}", class: tone(reply), "{reply}" }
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
        section { class: "demo", "aria-labelledby": "demo-title",
            h2 { id: "demo-title", "Reading a command" }
            div { class: "demo-controls",
                div { class: "demo-buttons",
                    Button { variant: ButtonVariant::Action, onclick: play,
                        if playing() { "Pause" } else { "Play" }
                    }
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
            p { class: "demo-summary", "{scene.summary}" }
            div { class: "demo-stage",
                div { class: "demo-code", style: "--demo-lines: {steller_demo::tallest()}",
                    div { class: "demo-file", "{step.code.file}" }
                    // Keyed on the function, so each opens scrolled to its start.
                    for code in [step.code] {
                        div { key: "{code.code}", class: "code-block",
                            Code { code, line: code.line(step.line, step.nth) }
                        }
                    }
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
    fn a_long_buffer_keeps_both_ends() {
        let long = [b"$3040\r\n".as_slice(), &[b'x'; 3040], b"\r\n"].concat();
        let text = shown(&long, 0..long.len());
        assert!(text.starts_with(r"$3040\r\nxxx"), "{text}");
        assert!(text.ends_with(r"...xxxxxxxx\r\n"), "{text}");
    }
}
