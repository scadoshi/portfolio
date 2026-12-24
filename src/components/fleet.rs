use dioxus::prelude::*;
use orangui::{Chip, Replay};

use crate::stats;

/// Which measurement the bars show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Metric {
    Tests,
    Lines,
    Lints,
}

impl Metric {
    const ALL: [Metric; 3] = [Metric::Tests, Metric::Lines, Metric::Lints];

    fn label(self) -> &'static str {
        match self {
            Self::Tests => "Tests",
            Self::Lines => "Lines",
            Self::Lints => "Clippy lints",
        }
    }

    fn of(self, counts: &stats::Counts) -> Option<u64> {
        match self {
            Self::Tests => Some(counts.tests),
            Self::Lines => Some(counts.lines),
            Self::Lints => counts.clippy_lints,
        }
    }
}

/// A count as a chart coordinate. Counts are far below 2^52, so nothing is lost.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "counts sit far below 2^53, so the float is exact; std has no From<u64> for f64"
)]
fn px(n: u64) -> f64 {
    n as f64
}

const LABEL_WIDTH: f64 = 204.0;
const CHART_WIDTH: f64 = 640.0;
const ROW_HEIGHT: f64 = 22.0;
const BAR_HEIGHT: f64 = 14.0;
/// The entrance: rows start this far apart, and a value follows its bar by
/// this much. The durations are in the stylesheet.
const ROW_STAGGER_MS: usize = 45;
const VALUE_AFTER_MS: usize = 350;

/// One repository's row as drawn: its rank under the chosen metric sets `y`
/// and the entrance delay.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placed<'src> {
    name: &'src str,
    value: u64,
    y: f64,
    width: f64,
    delay_ms: usize,
}

/// Every repository heron measures, as bars of one metric, drawn from the same
/// snapshot the cards use. Renders nothing when nothing has been measured.
#[component]
pub fn Fleet() -> Element {
    let run = use_context::<Replay>().0();
    let live = use_context::<stats::Live>();
    let mut metric = use_signal(|| Metric::Tests);
    let live = live.read();
    let Some((snapshot, source)) = stats::current(live.as_ref()) else {
        return rsx! {};
    };
    let chosen = metric();
    // `(name, value)` for every measured repository, largest first.
    let mut rows: Vec<(&str, u64)> = snapshot
        .repos
        .iter()
        .filter_map(|repo| {
            let value = chosen.of(repo.counts.as_ref()?)?;
            let name = repo.repo.rsplit('/').next().unwrap_or(&repo.repo);
            Some((name, value))
        })
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    if rows.is_empty() {
        return rsx! {};
    }
    let max = px(rows
        .iter()
        .map(|(_, value)| *value)
        .max()
        .unwrap_or(1)
        .max(1));
    let span = CHART_WIDTH - LABEL_WIDTH - 60.0;
    let height = px(u64::try_from(rows.len()).unwrap_or(u64::MAX)) * ROW_HEIGHT + 4.0;
    let measured_at = snapshot
        .repos
        .iter()
        .filter_map(|repo| repo.counts.as_ref())
        .map(|counts| counts.measured_at.as_str())
        .max()
        .unwrap_or_default();
    // The day, as the other chips print dates.
    let measured_on = measured_at.get(..10).unwrap_or(measured_at);
    let when = match source {
        stats::Source::Live => format!("measured by Heron on {measured_on}"),
        stats::Source::AsOf(day) => format!("as Heron answered on {day}"),
    };

    // Each row's place and size, in name order: the DOM order never changes
    // with the metric, only the transforms and widths do.
    let mut placed: Vec<Placed<'_>> = rows
        .iter()
        .enumerate()
        .map(|(rank, (name, value))| Placed {
            name,
            value: *value,
            y: px(u64::try_from(rank).unwrap_or(u64::MAX)) * ROW_HEIGHT + 2.0,
            width: (px(*value) / max * span).max(1.0),
            delay_ms: rank.saturating_mul(ROW_STAGGER_MS),
        })
        .collect();
    placed.sort_by(|a, b| a.name.cmp(b.name));

    rsx! {
        div { class: "fleet",
            // The shared Chip, so the toggles look like every other toggle
            // across zwipe.net and the app: selected is accent-secondary.
            div { class: "fleet-metrics",
                for option in Metric::ALL {
                    Chip {
                        key: "{option.label()}",
                        selected: option == chosen,
                        onclick: move |_| metric.set(option),
                        "{option.label()}"
                    }
                }
            }
            // The scroller fades out at its sides, which would take a focus ring with it, so the
            // frame draws the ring.
            div { class: "chart-frame",
            div { class: "chart-scroll scroll-fade-x",
            // Keyed on the replay count: a theme pick makes a new key, a new
            // SVG, and every animation below starts over.
            for run in [run] {
            svg {
                key: "run{run}",
                class: "fleet-chart",
                view_box: "0 0 {CHART_WIDTH} {height}",
                role: "img",
                "aria-label": "{chosen.label()} per repository",
                // Each row is a group placed by a transform and each bar's width
                // is a style, so a change of metric glides: rows swap places and
                // bars grow or shrink where they are, with the CSS transitions on
                // .fleet-row and .fleet-bar. Keyed by name and drawn in name
                // order, so a re-sort keeps every node where it is in the DOM and
                // the entrance below plays once per SVG.
                for row in placed.iter() {
                    g {
                        key: "{row.name}",
                        class: "fleet-row",
                        style: "transform: translate(0px, {row.y}px)",
                        text {
                            class: "fleet-name",
                            x: "{LABEL_WIDTH - 10.0}",
                            y: "{BAR_HEIGHT - 3.0}",
                            text_anchor: "end",
                            "{row.name}"
                        }
                        // The entrance grows each bar from the left, a row at a
                        // time, and the value fades in after it.
                        rect {
                            class: "fleet-bar",
                            x: "{LABEL_WIDTH}",
                            y: "0",
                            height: "{BAR_HEIGHT}",
                            rx: "3",
                            style: "width: {row.width}px; animation-delay: {row.delay_ms}ms",
                        }
                        text {
                            class: "fleet-value",
                            x: "0",
                            y: "{BAR_HEIGHT - 3.0}",
                            style: "transform: translateX({LABEL_WIDTH + row.width + 6.0}px); animation-delay: {row.delay_ms + VALUE_AFTER_MS}ms",
                            "{orangui::with_separators(row.value)}"
                        }
                    }
                }
            }
            }
            }
            }
            div { class: "tag-row fleet-caption",
                span { class: "tag tag-fact", "{when}" }
            }
        }
    }
}
