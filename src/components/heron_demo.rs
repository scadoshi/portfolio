use std::fmt::Write as _;

use dioxus::prelude::*;
use orangui::icons::ExternalArrow;

use crate::components::demo_motion::{self, Motion};
use crate::components::demo_player::{Place, Player};
use crate::components::heron_chart::{self, Band, KILLED_AT, LIMIT, PEAK, Point, Scale, Window};
use crate::heron_demo::{Heron, Step};

/// `UptimeRobot`'s article about the week the demo shows.
const ARTICLE: &str = "https://uptimerobot.com/blog/community-spotlight-scotty-fermo/";
/// How wide the chart is taken to be until the browser says, in CSS pixels.
const WIDTH: f64 = 600.0;
/// About how wide a character of a label is, in CSS pixels.
const CHARACTER: f64 = 7.2;
/// The space between a label and the edge it stands at (`--space-2`), in CSS pixels.
const INSET: f64 = 8.0;

/// A number as CSS and SVG take it, short enough that a frame's markup stays small.
fn short(value: f64) -> String {
    format!("{value:.3}")
}

/// `part` of the chart as a CSS percentage.
fn percent(part: f64) -> String {
    format!("{:.3}%", part * 100.0)
}

/// `line` as an SVG path in the chart's `viewBox`, a thousand units each way.
fn path(line: &[Point]) -> String {
    let mut out = String::new();
    for (i, (x, y)) in line.iter().enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        // Writing to a string never fails.
        let _ = write!(out, "{command}{:.1} {:.1}", x * 1000.0, y * 1000.0);
    }
    out
}

/// The area between `top` and `bottom`, two lines that run the same way.
fn area(top: &[Point], bottom: &[Point]) -> String {
    let around: Vec<Point> = top
        .iter()
        .copied()
        .chain(bottom.iter().rev().copied())
        .collect();
    format!("{}Z", path(&around))
}

/// How far a label that needs `needed` pixels has faded in when it has `room`.
fn fits(room: f64, needed: f64) -> f64 {
    ((room - needed) / 4.0).clamp(0.0, 1.0)
}

/// The room `text` takes with its inset, in pixels.
fn needs(text: &str) -> f64 {
    let characters = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    f64::from(characters).mul_add(CHARACTER, INSET)
}

/// Which way a label runs from its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Right,
    Left,
    Middle,
}

/// A label on the chart, centered on `top`. `short` takes the words' place where the chart is
/// narrow.
#[component]
fn Label(
    x: f64,
    top: String,
    words: &'static str,
    #[props(default)] short: Option<&'static str>,
    #[props(default = Side::Right)] side: Side,
    #[props(default)] tone: &'static str,
    #[props(default = 1.0)] shown: f64,
    /// The pixels it has to fit in before it shows, if it stands in something that grows.
    #[props(default)]
    room: Option<f64>,
) -> Element {
    if shown < 0.01 {
        return rsx! {};
    }
    let side = match side {
        Side::Right => "",
        Side::Left => "heron-left",
        Side::Middle => "heron-middle",
    };
    let opacity = |text: &str| self::short(room.map_or(1.0, |room| fits(room, needs(text))));
    rsx! {
        span {
            class: "heron-label {side} {tone}",
            style: "left: {percent(x)}; top: {top}; opacity: {self::short(shown)}",
            span {
                class: if short.is_some() { "heron-long" },
                style: "opacity: {opacity(words)}",
                "{words}"
            }
            if let Some(short) = short {
                span { class: "heron-short", style: "opacity: {opacity(short)}", "{short}" }
            }
        }
    }
}

/// The chart's drawing, stretched over its box. Lines keep their width.
#[component]
fn Drawing(children: Element) -> Element {
    rsx! {
        svg {
            class: "heron-drawing",
            view_box: "0 0 1000 1000",
            preserve_aspect_ratio: "none",
            {children}
        }
    }
}

/// An area of memory and the line on top of it.
#[component]
fn Memory(tone: &'static str, top: Vec<Point>, bottom: Vec<Point>) -> Element {
    rsx! {
        path { class: "heron-area {tone}", d: area(&top, &bottom) }
        path { class: "heron-line {tone}", d: path(&top) }
    }
}

/// A line straight down from the limit as Heron is killed, `fallen` of the way.
#[component]
fn Kill(x: f64, scale: Scale, fallen: f64) -> Element {
    let top = scale.y(LIMIT);
    let bottom = heron_chart::lerp(top, 1.0, fallen.clamp(0.0, 1.0).powi(2));
    rsx! {
        path { class: "heron-kill demo-error", d: path(&[(x, top), (x, bottom)]) }
    }
}

/// The bottom line while Heron is gone.
#[component]
fn Gone(from: f64, to: f64) -> Element {
    rsx! {
        path { class: "heron-kill demo-error", d: path(&[(from, 0.998), (to, 0.998)]) }
    }
}

/// Where the line has come to.
#[component]
fn Head(x: f64, y: f64) -> Element {
    rsx! {
        span { class: "heron-head", style: "left: {percent(x)}; top: {percent(y)}" }
    }
}

/// Six days of kills over the checks that missed them, all but one.
#[component]
fn SixDays(time: f64, scale: Scale, width: f64) -> Element {
    let window = Window::at(time);
    let now = heron_chart::day(time);
    let near = window.closeness();
    let lives = heron_chart::lives().filter(|life| life.from <= now && life.to > window.from);
    let lives: Vec<_> = lives.collect();
    let floor = |line: &[Point]| line.iter().map(|(x, _)| (*x, 1.0)).collect::<Vec<_>>();
    let memory = lives
        .iter()
        .find(|life| (life.from..life.to).contains(&now))
        .map_or(0.0, |life| life.memory(now));
    // The first close-up leaves the least room beside its kill.
    let beside = heron_chart::close_ups()
        .next()
        .map_or(0.0, |kill| (1.0 - Window::at(0.0).x(kill)) * width);
    let back = if beside < needs("Back in 5 seconds") {
        "Back in 5 s"
    } else {
        "Back in 5 seconds"
    };
    rsx! {
        Drawing {
            for life in lives.iter().copied() {
                {
                    let line = heron_chart::points(life.from, life.to.min(now), |day| life.memory(day));
                    let line: Vec<Point> = line
                        .into_iter()
                        .map(|(day, memory)| (window.x(day), scale.y(memory)))
                        .collect();
                    rsx! {
                        Memory { tone: "heron-own heron-days", bottom: floor(&line), top: line }
                        if life.is_killed && now >= life.to {
                            Kill {
                                x: window.x(life.to),
                                scale,
                                fallen: heron_chart::gone(life.to, now) / 0.18,
                            }
                        }
                    }
                }
            }
            for kill in heron_chart::close_ups().filter(|kill| near > 0.01 && now >= *kill) {
                Gone { from: window.x(kill), to: window.x(heron_chart::gap_end(kill, now)) }
            }
        }
        for kill in heron_chart::close_ups().filter(|kill| now >= *kill) {
            {
                let gone = heron_chart::gone(kill, now);
                let x = window.x(kill);
                let y = percent(scale.y(LIMIT));
                let ring = (gone * 2.2).min(1.0);
                rsx! {
                    if ring < 1.0 {
                        span {
                            class: "heron-ring demo-error",
                            style: "left: {percent(x)}; top: {y}; opacity: {short((1.0 - ring) * near)}; transform: translate(-50%, -50%) scale({short(heron_chart::lerp(0.12, 1.0, heron_chart::soft(ring)))})",
                        }
                    }
                    Label {
                        x,
                        top: "calc({y} + 1rem)",
                        words: "Killed",
                        tone: "heron-inset heron-strong demo-error",
                        shown: near * (gone * 6.0).min(1.0),
                    }
                    Label {
                        x,
                        top: "calc({y} + 2.25rem)",
                        words: back,
                        tone: "heron-inset",
                        shown: near * ((gone - 0.8) * 5.0).clamp(0.0, 1.0),
                    }
                }
            }
        }
        if now < 6.0 {
            Head { x: window.x(now), y: scale.y(memory) }
        }
        Checks { window, now }
    }
}

/// `UptimeRobot`'s checks and the days they fall on, under the chart.
#[component]
fn Checks(window: Window, now: f64) -> Element {
    let near = window.closeness();
    // All six days are in view.
    let far = ((window.to - window.from - 3.0) / 2.0).clamp(0.0, 1.0);
    let days = ["1", "2", "3", "4", "5", "6"];
    let long = ["Day 1", "Day 2", "Day 3", "Day 4", "Day 5", "Day 6"];
    rsx! {
        for (day, is_late) in heron_chart::checks() {
            {
                let shown = heron_chart::soft((now - day) / 0.05f64.mul_add(1.0 - near, 0.012));
                let x = window.x(day);
                let state = if is_late { "heron-late" } else { "demo-ok" };
                rsx! {
                    if shown > 0.01 && (-0.1..1.1).contains(&x) {
                        span {
                            class: "heron-check {state}",
                            style: "left: {percent(x)}; --near: {short(near)}; transform: translate(-50%, -50%) scale({short(shown)})",
                        }
                    }
                    if is_late {
                        Label {
                            x,
                            top: "calc(100% + 1.25rem)",
                            words: "Timed out",
                            side: Side::Middle,
                            tone: "heron-timed-out heron-strong heron-late",
                            shown: ((now - day) / 0.01).clamp(0.0, 1.0),
                        }
                    }
                }
            }
        }
        for ((day, long), number) in days.into_iter().zip(long).zip(0..) {
            {
                let day_starts = f64::from(number);
                let tone = if now > day_starts { "" } else { "heron-muted" };
                rsx! {
                    Label {
                        x: window.x(day_starts + 0.5),
                        top: "calc(100% + 4.25rem)",
                        words: long,
                        short: day,
                        side: Side::Middle,
                        tone,
                        shown: far,
                    }
                }
            }
        }
        Label {
            x: 0.0,
            top: "calc(100% + 4.25rem)",
            words: "UptimeRobot, every 5 minutes",
            tone: "heron-muted",
            shown: near,
        }
    }
}

/// How a band is colored and labeled, and where along the chart its label starts.
fn band_look(band: Band) -> (&'static str, &'static str, &'static str, f64) {
    match band {
        Band::Kept => (
            "heron-own",
            "glibc kept, 66 to 100 MB",
            "glibc kept, 66 to 100 MB",
            0.0,
        ),
        Band::Tarball => (
            "heron-tarball",
            "Zwipe's tarball, 24 MB",
            "Tarball, 24 MB",
            0.35,
        ),
        Band::Copy => ("heron-copy", "Its second copy, 24 MB", "Copy, 24 MB", 0.49),
        Band::Files => ("heron-files", "Files in /tmp", "/tmp files", KILLED_AT),
    }
}

/// One count before the fix: each thing it put in memory on top of the last, up to the limit.
#[component]
fn OneCount(time: f64, scale: Scale, width: f64) -> Element {
    let head = heron_chart::count_before(time);
    let end = head.min(KILLED_AT);
    let fallen = (head - KILLED_AT) / 0.02;
    let bands: Vec<Band> = Band::ALL
        .into_iter()
        .filter(|band| end > band.from())
        .collect();
    let edge = |band: Band, height: fn(Band, f64) -> f64| {
        heron_chart::points(band.from(), end, |x| scale.y(height(band, x)))
    };
    rsx! {
        Drawing {
            for band in bands.iter().copied() {
                Memory {
                    tone: band_look(band).0,
                    top: edge(band, Band::top),
                    bottom: edge(band, Band::bottom),
                }
            }
            if fallen > 0.0 {
                Kill { x: KILLED_AT, scale, fallen }
                Gone { from: KILLED_AT, to: head }
            }
        }
        for band in bands.iter().copied() {
            {
                let (_, words, short, x) = band_look(band);
                let middle = f64::midpoint(band.top(KILLED_AT), band.bottom(KILLED_AT));
                rsx! {
                    if band == Band::Files {
                        Label {
                            x,
                            top: percent(scale.y(middle)),
                            words,
                            short,
                            side: Side::Left,
                            tone: "heron-inset",
                            shown: ((end - 0.77) * 16.0).clamp(0.0, 1.0),
                        }
                    } else {
                        Label {
                            x,
                            top: percent(scale.y(middle)),
                            words,
                            short,
                            tone: "heron-inset",
                            room: (end - x) * width,
                        }
                    }
                }
            }
        }
        if fallen > 0.0 {
            Label {
                x: KILLED_AT,
                top: "calc({percent(scale.y(LIMIT))} + 1rem)",
                words: "Killed",
                tone: "heron-inset heron-strong demo-error",
                shown: fallen.min(1.0),
            }
        }
    }
}

/// A count after the fix: Heron near 20 MB, the page cache over it, and what goes to disk.
#[component]
fn TheFix(time: f64, scale: Scale, width: f64) -> Element {
    let head = heron_chart::count_after(time);
    let line =
        |memory: fn(f64, f64) -> f64| heron_chart::points(0.0, head, |x| scale.y(memory(time, x)));
    let own = line(heron_chart::own_memory);
    let floor: Vec<Point> = own.iter().map(|(x, _)| (*x, 1.0)).collect();
    let level = scale.y(heron_chart::own_memory(time, 0.0));
    // The cache's label stands at the right end of the files, where the cache is tallest.
    let (_, full) = heron_chart::Write::Files.range();
    let has_peaked = ((head - full + 0.012) / 0.012).clamp(0.0, 1.0);
    rsx! {
        Drawing {
            Memory { tone: "heron-cache", top: line(heron_chart::with_cache), bottom: own.clone() }
            Memory { tone: "heron-own", top: own, bottom: floor }
        }
        Head { x: head, y: scale.y(heron_chart::own_memory(time, head)) }
        Label {
            x: 0.0,
            top: "calc({percent(level)} - 0.875rem)",
            words: "Near 20 MB",
            tone: "heron-inset",
            shown: heron_chart::span(time, 34.0, 34.6),
        }
        Label {
            x: full,
            top: percent(scale.y(38.0)),
            words: "Page cache the kernel can take back",
            short: "Page cache",
            side: Side::Left,
            tone: "heron-inset",
            shown: has_peaked,
        }
        Label {
            x: full,
            top: "calc({percent(scale.y(PEAK))} - 0.75rem)",
            words: "96 MB peak, mostly page cache",
            side: Side::Left,
            shown: has_peaked,
        }
        for write in heron_chart::Write::ALL {
            for (i, from) in write.chunks().enumerate() {
                {
                    let fallen = (head - from) / 0.035;
                    let y = percent(scale.y(heron_chart::own_memory(time, from)));
                    let shown = (fallen * 5.0).min((1.0 - fallen) * 5.0).min(1.0);
                    rsx! {
                        if fallen > 0.0 && fallen < 1.0 {
                            span {
                                key: "{i}",
                                class: "heron-chunk {write_look(write).0}",
                                style: "left: {percent(from)}; top: calc({y} + ({percent(1.0)} - {y} + var(--disk)) * {short(fallen.powi(2))}); opacity: {short(shown)}",
                            }
                        }
                    }
                }
            }
        }
        Disk { head, width }
    }
}

/// How what is written to disk is colored, and its labels from the longest to the shortest.
fn write_look(write: heron_chart::Write) -> (&'static str, [&'static str; 3]) {
    match write {
        heron_chart::Write::Tarball => (
            "heron-tarball",
            ["Portfolio's tarball, 36 MB", "Tarball, 36 MB", "Tarball"],
        ),
        heron_chart::Write::Files => ("heron-files", ["Its files", "Its files", "Files"]),
    }
}

/// What the count has written to disk by `head`, under the chart.
#[component]
fn Disk(#[props(default)] head: f64, width: f64) -> Element {
    rsx! {
        div { class: "heron-disk",
            for write in heron_chart::Write::ALL {
                {
                    let (from, end) = write.range();
                    let to = end.min(head);
                    let (tone, [long, middle, least]) = write_look(write);
                    let full = (end - from) * width;
                    let words = [long, middle]
                        .into_iter()
                        .find(|words| fits(full, needs(words)) >= 1.0)
                        .unwrap_or(least);
                    rsx! {
                        if to > from {
                            div {
                                class: "heron-write {tone}",
                                style: "left: {percent(from)}; width: {percent(to - from)}",
                                Label {
                                    x: 0.0,
                                    top: "50%",
                                    words,
                                    tone: "heron-inset",
                                    room: (to - from) * width,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The chart, one picture fading into the next when a press goes to another scene.
#[component]
fn Chart(step: &'static Step, visit: u32, scene: usize) -> Element {
    let motion = use_context::<Motion>();
    let pictures = demo_motion::use_timeline(step.stretch, visit);
    rsx! {
        div {
            class: "demo-state demo-pictures heron",
            class: if scene == 0 { "heron-wide" },
            class: if (motion.playing)() { "heron-playing" },
            role: "img",
            aria_label: "Heron's memory against its limit",
            for layer in pictures {
                Drawn {
                    key: "{layer.id}",
                    class: layer.class(),
                    style: layer.value.style(),
                    time: layer.value.time,
                }
            }
        }
    }
}

/// The chart at `time` of its timeline, one scene fading into the next as the code makes room
/// for itself.
#[component]
fn Drawn(class: &'static str, style: String, time: f64) -> Element {
    let mut width = use_signal(|| WIDTH);
    let scale = Scale::at(time);
    let span = |from, to| heron_chart::span(time, from, to);
    let open = span(17.6, 18.8);
    let first = 1.0 - span(17.4, 18.3);
    let second = span(18.0, 18.8) * (1.0 - span(31.6, 32.4));
    let third = span(31.8, 32.6);
    let limit = percent(scale.y(scale.limit));
    let raised = span(43.4, 44.0);
    let today = heron_chart::day(time).floor().min(5.0) + 1.0;
    let layer = |shown: f64| format!("opacity: {}", short(shown));
    rsx! {
        div {
            class: "{class}",
            style: "{style}; --open: {short(open)}",
            if first > 0.01 {
                div { class: "heron-day", style: layer(first), "Day {today}" }
            }
            div {
                class: "heron-plot",
                onresize: move |event| {
                    if let Ok(size) = event.get_content_box_size() {
                        width.set(size.width);
                    }
                },
                if first > 0.01 {
                    div { class: "heron-scene", style: layer(first),
                        SixDays { time, scale, width: width() }
                    }
                }
                if second.max(third) > 0.01 {
                    div { class: "heron-scene", style: layer(second.max(third)),
                        Label {
                            x: 0.0,
                            top: "calc(100% + 0.9375rem)",
                            words: "Disk",
                            tone: "heron-muted",
                        }
                        if third < 0.01 {
                            Disk { width: width() }
                        }
                    }
                }
                if second > 0.01 {
                    div { class: "heron-scene", style: layer(second),
                        OneCount { time, scale, width: width() }
                    }
                }
                if third > 0.01 {
                    div { class: "heron-scene", style: layer(third),
                        TheFix { time, scale, width: width() }
                    }
                }
                Drawing {
                    path { class: "heron-floor", d: path(&[(0.0, 1.0), (1.0, 1.0)]) }
                    path {
                        class: "heron-limit",
                        d: path(&[(0.0, scale.y(scale.limit)), (1.0, scale.y(scale.limit))]),
                    }
                }
                Label {
                    x: 0.0,
                    top: "calc({limit} - 0.8125rem)",
                    words: "128 MB limit",
                    shown: 1.0 - raised,
                }
                Label {
                    x: 0.0,
                    top: "calc({limit} - 0.8125rem)",
                    words: "256 MB limit",
                    shown: raised,
                }
            }
        }
    }
}

/// The week Heron kept being killed at its own memory limit, why, and the fix.
#[component]
pub(crate) fn HeronDemo() -> Element {
    let state = use_callback(move |(now, visit): (Place<Heron>, u32)| {
        let Some(step) = Heron::step(now.scene, now.step) else {
            return rsx! {};
        };
        rsx! {
            Chart { step, visit, scene: now.scene }
        }
    });
    rsx! {
        Player::<Heron> { title: "Killed at its own memory limit", state,
            p { class: "demo-note",
                "Drawn from the incident notes. Time is sped up and not to scale. "
                a { href: ARTICLE, "UptimeRobot wrote about it" ExternalArrow {} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Heron>();
    }

    #[test]
    fn an_area_goes_along_its_top_and_back_along_its_bottom() {
        let top = [(0.0, 0.5), (1.0, 0.25)];
        let bottom = [(0.0, 1.0), (1.0, 1.0)];
        assert_eq!(
            area(&top, &bottom),
            "M0.0 500.0L1000.0 250.0L1000.0 1000.0L0.0 1000.0Z"
        );
    }
}
