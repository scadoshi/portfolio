//! Home's first screen: the real contribution grid seen from inside a
//! globe, filling the screen, with the block-letter name flat over its middle. The
//! grid is a graphic only: no hover, no dates, no numbers.
//!
//! The year runs in bands of whole weeks, one under the other, two on a wide
//! screen and four on a tall one, so each day appears once. The middle of the
//! globe is farthest from the reader, so its cells are the smallest and
//! faintest, and they grow and tilt toward the edges.
//!
//! The splash plays once per page load. The cells fly in from the middle on
//! the first visit of a session (the shell's script adds `splash-play` to the
//! document) while the name decodes out of noise, then the grid dims so the
//! name reads. Coming back to Home shows it all settled. The name is served
//! blank so it never shows before it decodes; under reduced motion or with no
//! script the sheet draws it settled. Scrolling dissolves the screen and
//! brings the page in.

use dioxus::prelude::*;
use orangui::{Decode, SplashGate};

use crate::components::heatmap::{days_from_civil, weekday};
use crate::stats;

/// The name as block glyphs, drawn as text over the grid.
const NAME: &str = include_str!("../../assets/scotty.txt");

/// When the name starts to decode, in milliseconds after the screen mounts:
/// once the middle cells have landed.
const NAME_AT_MS: u32 = 350;

/// Whether the splash has already played in this page load.
static PLAYED: GlobalSignal<bool> = Signal::global(|| false);

/// How many rings the grid flies in as, center first.
const RINGS: usize = 24;
/// How long the outermost ring waits, in milliseconds.
const RING_SPREAD_MS: f64 = 390.0;
/// How much later each busier shade lands, in milliseconds, up to 60.
const SHADE_LAG_MS: f64 = 15.0;

/// Half the drawing's width and height in view-box units; the sheet stretches
/// it over the screen.
const HALF: f64 = 500.0;
/// The gap on each side of a cell, as a share of the cell's place.
const GAP: f64 = 0.09;
/// A cell's corner, as a share of its side.
const CORNER: f64 = 0.2;
/// The farthest cells' opacity; the nearest are solid.
const FAINTEST: f64 = 0.3;

/// How the year lies on the inside of a globe for one screen shape.
struct Globe {
    class: &'static str,
    bands: usize,
    /// How far the eye stands behind the globe's center, in radii. Nearer 0
    /// the middle looks deeper but the lines straighten.
    eye: f64,
    /// The longitude and latitude of the grid's outer edges, in degrees.
    span: (f64, f64),
    /// The share of those spans that reaches the screen's edges; the rest is
    /// cropped, so no corner of the screen is left empty.
    shown: (f64, f64),
}

const GLOBES: [Globe; 2] = [
    Globe {
        class: "splash-grid splash-wide",
        bands: 2,
        eye: 0.3,
        span: (80.0, 72.0),
        shown: (0.9, 0.92),
    },
    Globe {
        class: "splash-grid splash-tall",
        bands: 4,
        eye: 0.45,
        span: (75.0, 66.0),
        shown: (0.9, 0.92),
    },
];

impl Globe {
    /// A point of the grid, each axis -1 to 1, as seen: its place before
    /// framing and its distance from the eye.
    fn see(&self, (a, b): (f64, f64)) -> (f64, f64, f64) {
        let lon = a * self.span.0.to_radians();
        let lat = b * self.span.1.to_radians();
        let depth = self.eye + lat.cos() * lon.cos();
        (lat.cos() * lon.sin() / depth, lat.sin() / depth, depth)
    }

    /// The half width and height of what the screen shows: the width where
    /// the side edge comes closest in, at its corners, and the height at the
    /// middle of the top edge.
    fn frame(&self) -> (f64, f64) {
        (
            self.see((self.shown.0, self.shown.1)).0,
            self.see((0.0, self.shown.1)).1,
        )
    }

    /// The path of the cell in `column` and `row`, a rounded square drawn on
    /// the globe, and its opacity, fainter the farther it is.
    fn cell(&self, column: usize, row: usize, columns: usize, rows: usize) -> (String, f64) {
        let (width, height) = (2.0 / num(columns), 2.0 / num(rows));
        let (left, top) = (num(column) * width - 1.0, num(row) * height - 1.0);
        let (x0, x1) = (left + GAP * width, left + (1.0 - GAP) * width);
        let (y0, y1) = (top + GAP * height, top + (1.0 - GAP) * height);
        let (rx, ry) = (CORNER * (x1 - x0), CORNER * (y1 - y0));
        let frame = self.frame();
        let at = |x: f64, y: f64| {
            let (u, v, _) = self.see((x, y));
            format!("{:.1} {:.1}", u / frame.0 * HALF, v / frame.1 * HALF)
        };
        let path = format!(
            "M{}L{}Q{} {}L{}Q{} {}L{}Q{} {}L{}Q{} {}Z",
            at(x0 + rx, y0),
            at(x1 - rx, y0),
            at(x1, y0),
            at(x1, y0 + ry),
            at(x1, y1 - ry),
            at(x1, y1),
            at(x1 - rx, y1),
            at(x0 + rx, y1),
            at(x0, y1),
            at(x0, y1 - ry),
            at(x0, y0 + ry),
            at(x0, y0),
            at(x0 + rx, y0),
        );
        let middle = self.see((0.0, 0.0)).2;
        let side = self.see((self.shown.0, 0.0)).2;
        let depth = self.see((left + width / 2.0, top + height / 2.0)).2;
        let near = ((middle - depth) / (middle - side)).clamp(0.0, 1.0);
        (path, FAINTEST + (1.0 - FAINTEST) * near)
    }
}

/// A day's place as (week, weekday) and its GitHub shade, 0 to 4.
fn days() -> Vec<(usize, usize, usize)> {
    let Some((calendar, _)) = stats::calendar(None) else {
        return Vec::new();
    };
    let Some(first) = calendar
        .days
        .first()
        .and_then(|day| days_from_civil(&day.date))
    else {
        return Vec::new();
    };
    let first_sunday = first.saturating_sub(weekday(first));
    calendar
        .days
        .iter()
        .filter_map(|day| {
            let serial = days_from_civil(&day.date)?;
            let week = usize::try_from(serial.saturating_sub(first_sunday) / 7).ok()?;
            let row = usize::try_from(weekday(serial)).ok()?;
            Some((week, row, usize::from(day.level.min(4))))
        })
        .collect()
}

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "cell counts stay far below 2^52"
)]
fn num(index: usize) -> f64 {
    index as f64
}

/// The latest whole bands of weeks, as (column, row, shade): the year runs
/// left to right along the top band, then along each one under it.
fn banded(days: &[(usize, usize, usize)], bands: usize) -> (Vec<(usize, usize, usize)>, usize) {
    let weeks = days
        .iter()
        .map(|d| d.0.saturating_add(1))
        .max()
        .unwrap_or(1);
    let columns = weeks.checked_div(bands).unwrap_or(1).max(1);
    let skipped = weeks.saturating_sub(columns.saturating_mul(bands));
    let cells = days
        .iter()
        .filter_map(|&(week, day, level)| {
            let week = week.checked_sub(skipped)?;
            let band = week.checked_div(columns)?;
            let column = week.checked_rem(columns)?;
            Some((column, band.saturating_mul(7).saturating_add(day), level))
        })
        .collect();
    (cells, columns)
}

/// A ring, a shade and the column and row of each of its cells.
type Group = (usize, usize, Vec<(usize, usize)>);

/// The cells grouped by shade and by ring from the middle of the grid.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a ring index from a ratio in 0..=1"
)]
fn groups(cells: &[(usize, usize, usize)], columns: usize, rows: usize) -> Vec<Group> {
    let (cx, cy) = ((num(columns) - 1.0) / 2.0, (num(rows) - 1.0) / 2.0);
    let far = cx.hypot(cy);
    let mut groups: Vec<Group> = Vec::new();
    for &(column, row, level) in cells {
        let distance = (num(column) - cx).hypot(num(row) - cy) / far;
        let ring = ((distance * (RINGS - 1) as f64).round() as usize).min(RINGS - 1);
        match groups
            .iter_mut()
            .find(|(r, l, _)| *r == ring && *l == level)
        {
            Some((_, _, list)) => list.push((column, row)),
            None => groups.push((ring, level, vec![(column, row)])),
        }
    }
    groups.sort_by_key(|(ring, level, _)| (*ring, *level));
    groups
}

/// When a ring's cells of a shade start to fly, in milliseconds.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "ring and shade indexes are tiny"
)]
fn delay(ring: usize, level: usize) -> f64 {
    ring as f64 * RING_SPREAD_MS / (RINGS - 1) as f64 + level as f64 * SHADE_LAG_MS
}

const SHADE_CLASS: [&str; 5] = ["splash-empty", "heat-1", "heat-2", "heat-3", "heat-4"];

/// The year as an SVG on one globe. The view box's middle is the globe's, so
/// the cells fly in around the origin.
fn grid(globe: &Globe, days: &[(usize, usize, usize)]) -> Element {
    let (cells, columns) = banded(days, globe.bands);
    let rows = globe.bands.saturating_mul(7);
    let side = HALF * 2.0;
    rsx! {
        svg {
            class: globe.class,
            view_box: "-{HALF} -{HALF} {side} {side}",
            preserve_aspect_ratio: "none",
            "aria-hidden": "true",
            for (ring, level, list) in groups(&cells, columns, rows) {
                g {
                    key: "{ring}-{level}",
                    class: "splash-fly",
                    style: "--d: {delay(ring, level)}ms",
                    g { class: if level > 0 { "splash-dim" } else { "splash-track" },
                        for (column, row) in list {
                            {
                                let (path, opacity) = globe.cell(column, row, columns, rows);
                                rsx! {
                                    path {
                                        class: SHADE_CLASS.get(level).copied().unwrap_or(""),
                                        d: "{path}",
                                        fill_opacity: "{opacity:.2}",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Holds the [`Decode`] in `children` until [`NAME_AT_MS`] after mount.
#[component]
fn Gated(children: Element) -> Element {
    let mut open = use_signal(|| false);
    use_context_provider(|| SplashGate(open));
    use_future(move || async move {
        let mut wait = document::eval(&format!(
            "await new Promise((r) => setTimeout(r, {NAME_AT_MS})); dioxus.send(true);"
        ));
        // A closed channel opens the gate too, so the name never stays blank.
        let _ = wait.recv::<bool>().await;
        open.set(true);
    });
    children
}

/// The splash: the year on the inside of a globe with the name flat in front
/// of it.
/// Uses the build's snapshot only, so live numbers arriving later never
/// reshade it.
#[component]
pub(crate) fn Splash() -> Element {
    let first = use_hook(|| {
        let first = !*PLAYED.peek();
        if first {
            *PLAYED.write() = true;
        } else {
            // The class outlives the first visit, and would replay the
            // entrance on the elements this mount is about to add.
            document::eval("document.documentElement.classList.remove('splash-play')");
        }
        first
    });
    let days = days();
    rsx! {
        div { class: "splash",
            h1 { class: "sr-only", "Scotty Fermo" }
            div { class: "splash-field",
                for globe in &GLOBES {
                    {grid(globe, &days)}
                }
            }
            div { class: "splash-front",
                Gated {
                    pre {
                        class: "splash-name",
                        "aria-hidden": "true",
                        "data-art": NAME,
                        if first {
                            Decode { text: NAME }
                        } else {
                            "{NAME}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_globe_places_every_banded_day_once() {
        let days = days();
        for globe in &GLOBES {
            let (cells, columns) = banded(&days, globe.bands);
            let mut places: Vec<_> = cells.iter().map(|c| (c.0, c.1)).collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!(places.len(), cells.len(), "{}", globe.class);
            assert!(cells.len() > 350, "{}", cells.len());
            assert!(cells.iter().all(|c| c.0 < columns && c.1 < globe.bands * 7));
        }
    }

    #[test]
    fn the_year_fills_seven_weekday_rows() {
        let cells = days();
        assert!(cells.len() >= 365, "{}", cells.len());
        assert!(cells.iter().all(|(_, day, level)| *day < 7 && *level <= 4));
    }
}
