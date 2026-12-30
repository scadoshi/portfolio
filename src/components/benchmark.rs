use dioxus::prelude::*;
use orangui::icons::ExternalArrow;
use orangui::{ChartTip, Chip, Replay};

use crate::components::chart;

/// One row of steller's `BENCHMARKS.md`: `redis-benchmark` at a client count,
/// requests per second for steller and for Redis 8.10, median of three runs on
/// the same laptop with persistence off.
struct Row {
    clients: u32,
    steller_set: u32,
    redis_set: u32,
    steller_get: u32,
    redis_get: u32,
}

const ROWS: [Row; 9] = [
    Row {
        clients: 1,
        steller_set: 52_743,
        redis_set: 15_380,
        steller_get: 53_763,
        redis_get: 14_997,
    },
    Row {
        clients: 2,
        steller_set: 84_175,
        redis_set: 18_657,
        steller_get: 86_655,
        redis_get: 19_616,
    },
    Row {
        clients: 4,
        steller_set: 112_613,
        redis_set: 35_286,
        steller_get: 104_822,
        redis_get: 37_793,
    },
    Row {
        clients: 8,
        steller_set: 144_509,
        redis_set: 57_471,
        steller_get: 131_234,
        redis_get: 65_274,
    },
    Row {
        clients: 16,
        steller_set: 153_374,
        redis_set: 88_496,
        steller_get: 133_333,
        redis_get: 98_814,
    },
    Row {
        clients: 32,
        steller_set: 147_929,
        redis_set: 132_626,
        steller_get: 136_612,
        redis_get: 140_845,
    },
    Row {
        clients: 64,
        steller_set: 140_449,
        redis_set: 146_628,
        steller_get: 134_771,
        redis_get: 169_205,
    },
    Row {
        clients: 128,
        steller_set: 145_138,
        redis_set: 175_131,
        steller_get: 137_741,
        redis_get: 175_747,
    },
    Row {
        clients: 256,
        steller_set: 151_976,
        redis_set: 176_678,
        steller_get: 145_985,
        redis_get: 185_185,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Set,
    Get,
}

impl Command {
    fn label(self) -> &'static str {
        match self {
            Self::Set => "SET",
            Self::Get => "GET",
        }
    }

    fn of(self, row: &Row) -> (u32, u32) {
        match self {
            Self::Set => (row.steller_set, row.redis_set),
            Self::Get => (row.steller_get, row.redis_get),
        }
    }
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 320.0;
const LEFT: f64 = 56.0;
const RIGHT: f64 = 16.0;
const TOP: f64 = 16.0;
const BOTTOM: f64 = 44.0;
/// The top of the y axis, above the largest number in the table.
const Y_MAX: f64 = 200_000.0;
/// The entrance: the lines draw first, the dots pop in behind them from
/// `DOTS_AFTER_MS` with `DOT_STAGGER_MS` between them.
const DOTS_AFTER_MS: usize = 250;
const DOT_STAGGER_MS: usize = 90;
/// The width of the column that answers the pointer around each client count.
const SLOT: f64 = (WIDTH - LEFT - RIGHT) / 8.0;

/// Client counts are powers of two, so they sit evenly on a log axis: one slot
/// per row.
fn x_at(index: usize) -> f64 {
    let slots = f64::from(u8::try_from(ROWS.len().saturating_sub(1)).unwrap_or(u8::MAX));
    let i = f64::from(u8::try_from(index).unwrap_or(u8::MAX));
    LEFT + (WIDTH - LEFT - RIGHT) * i / slots
}

fn y_at(requests: u32) -> f64 {
    let span = HEIGHT - TOP - BOTTOM;
    HEIGHT - BOTTOM - span * f64::from(requests) / Y_MAX
}

/// What the hover chip says about a row, and where it sits: above the higher of the two points, in
/// percentages of the chart's width and height so it follows the chart at any size.
#[derive(Clone, Debug, PartialEq)]
struct Readout {
    text: String,
    left: f64,
    top: f64,
}

impl Readout {
    fn new(command: Command, index: usize) -> Option<Self> {
        let row = ROWS.get(index)?;
        let (ours, theirs) = command.of(row);
        Some(Self {
            text: format!(
                "{} clients: Steller {}, Redis {}",
                row.clients,
                orangui::with_separators(u64::from(ours)),
                orangui::with_separators(u64::from(theirs))
            ),
            left: x_at(index) / WIDTH * 100.0,
            top: y_at(ours.max(theirs)) / HEIGHT * 100.0,
        })
    }
}

/// The two series, with a dot on every measured point. Another command eases them to its numbers.
#[component]
fn Lines(command: Command) -> Element {
    let ours = ROWS.iter().map(|row| y_at(command.of(row).0));
    let theirs = ROWS.iter().map(|row| y_at(command.of(row).1));
    let target: Vec<f64> = ours.chain(theirs).collect();
    let heights = chart::use_glide(&target);
    let across = (0..ROWS.len()).map(x_at).cycle();
    let points: Vec<(f64, f64)> = across.zip(heights).collect();
    let (steller, redis) = points.split_at_checked(ROWS.len()).unwrap_or_default();
    rsx! {
        // pathLength 1 so one dash animation draws either curve; the dots pop in behind the pen on
        // their own delays.
        path { class: "chart-line bench-steller", d: "{orangui::curve(steller)}", path_length: "1" }
        path { class: "chart-line bench-redis", d: "{orangui::curve(redis)}", path_length: "1" }
        for (name, series) in [("steller", steller), ("redis", redis)] {
            for (i, (x, y)) in series.iter().enumerate() {
                circle {
                    key: "{name}{i}",
                    class: "bench-dot bench-{name}",
                    cx: "{x}",
                    cy: "{y}",
                    r: "3",
                    style: "animation-delay: {DOTS_AFTER_MS + i * DOT_STAGGER_MS}ms",
                }
            }
        }
    }
}

/// steller against Redis 8 on `redis-benchmark`, throughput by client count,
/// from the table in steller's `BENCHMARKS.md`. Inline so the lines take the
/// theme's colors: steller in the primary accent, Redis in the secondary.
#[component]
pub fn Benchmark() -> Element {
    let run = use_context::<Replay>().0();
    let mut command = use_signal(|| Command::Set);
    // The row under the pointer.
    let mut pointed = use_signal(|| None::<usize>);
    let chosen = command();
    let tip = pointed().and_then(|index| Readout::new(chosen, index));
    let ticks = [0u32, 50_000, 100_000, 150_000, 200_000];

    rsx! {
        div { class: "bench",
            div { class: "bench-commands",
                for option in [Command::Set, Command::Get] {
                    Chip {
                        key: "{option.label()}",
                        selected: option == chosen,
                        onclick: move |_| command.set(option),
                        "{option.label()}"
                    }
                }
            }
            // The scroller fades out at its sides, which would take a focus ring with it, so the
            // frame draws the ring.
            div { class: "chart-frame",
            div { class: "chart-scroll scroll-fade-x",
            // The chip is placed by percentages of the chart, so it lives in a
            // wrapper that holds only the chart.
            div { class: "chart-plot", onmouseleave: move |_| pointed.set(None),
            // Keyed on the replay count: a theme pick makes a new key, a new
            // SVG, and every animation below starts over.
            for run in [run] {
            svg {
                key: "run{run}",
                class: "bench-chart",
                view_box: "0 0 {WIDTH} {HEIGHT}",
                role: "img",
                "aria-label": "{chosen.label()} throughput by client count, Steller against Redis 8, one to 256 clients",
                // Grid and axes.
                for tick in ticks {
                    g { key: "y{tick}",
                        line {
                            class: "bench-grid",
                            x1: "{LEFT}", y1: "{y_at(tick)}", x2: "{WIDTH - RIGHT}", y2: "{y_at(tick)}",
                        }
                        text {
                            class: "bench-tick",
                            x: "{LEFT - 8.0}", y: "{y_at(tick) + 4.0}", text_anchor: "end",
                            "{tick / 1000}k"
                        }
                    }
                }
                for (i, row) in ROWS.iter().enumerate() {
                    g { key: "x{row.clients}",
                        line {
                            class: "bench-grid",
                            x1: "{x_at(i)}", y1: "{TOP}", x2: "{x_at(i)}", y2: "{HEIGHT - BOTTOM}",
                        }
                        text {
                            class: "bench-tick",
                            x: "{x_at(i)}", y: "{HEIGHT - BOTTOM + 16.0}", text_anchor: "middle",
                            "{row.clients}"
                        }
                    }
                }
                text {
                    class: "bench-axis",
                    x: "{LEFT + (WIDTH - LEFT - RIGHT) / 2.0}", y: "{HEIGHT - 6.0}", text_anchor: "middle",
                    "Concurrent clients, log scale"
                }
                text {
                    class: "bench-axis",
                    transform: "rotate(-90)",
                    x: "{-(TOP + (HEIGHT - TOP - BOTTOM) / 2.0)}", y: "12", text_anchor: "middle",
                    "Requests per second"
                }
                Lines { command: chosen }
                // A hit column per client count.
                for (i, row) in ROWS.iter().enumerate() {
                    rect {
                        key: "h{row.clients}",
                        class: "bench-hit",
                        x: "{x_at(i) - SLOT / 2.0}",
                        y: "{TOP}",
                        width: "{SLOT}",
                        height: "{HEIGHT - TOP - BOTTOM}",
                        onmouseenter: move |_| pointed.set(Some(i)),
                        onclick: move |_| pointed.set(Some(i)),
                    }
                }
            }
            }
            if let Some(Readout { text, left, top }) = tip {
                ChartTip { text, left, top, class: "tag tag-p1" }
            }
            }
            }
            }
            div { class: "bench-legend",
                span { class: "bench-key bench-steller", "Steller" }
                span { class: "bench-key bench-redis", "Redis 8.10" }
            }
            p { class: "bench-caption",
                "redis-benchmark, median of three runs, same laptop, Redis with persistence off, single-threaded client. The low end is wake-up latency, not processing: pipelined, Steller does 509k SET per second on one connection. Above 32 clients every session queues on one mutex. "
                a { href: "https://github.com/scadoshi/steller/blob/2d3afda/BENCHMARKS.md",
                    "BENCHMARKS.md"
                    ExternalArrow {}
                }
                " has the latencies and the caveats; these are its numbers from Sep 19, 2026."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chip_names_the_chosen_command_s_numbers_above_the_higher_point() {
        let [set, get] = [Command::Set, Command::Get].map(|command| Readout::new(command, 5));
        let (set, get) = (set.unwrap(), get.unwrap());
        assert_eq!(set.text, "32 clients: Steller 147,929, Redis 132,626");
        assert_eq!(get.text, "32 clients: Steller 136,612, Redis 140,845");
        assert!((set.top - y_at(147_929) / HEIGHT * 100.0).abs() < 1e-9);
        assert!((get.top - y_at(140_845) / HEIGHT * 100.0).abs() < 1e-9);
        assert!((set.left - get.left).abs() < f64::EPSILON);
    }
}
