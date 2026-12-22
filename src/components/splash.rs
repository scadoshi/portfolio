//! Home's first screen: the real contribution grid, a year of days in
//! calendar order in big cells, cropped at the screen's left edge, with
//! the block-letter name laid over it. The grid is a graphic only: no
//! hover, no dates, no numbers.
//!
//! The cells sit on the face of a globe: the middle of the weeks on screen
//! nearest, cells shrinking and turning away toward the edges.
//!
//! The cells fly in from the middle of the weeks on screen on the first
//! visit of a session (the shell's script adds `splash-play` to the
//! document), then the name arrives and the grid dims so the name reads. Without that class, under
//! reduced motion or with no script, the settled state shows.

use dioxus::prelude::*;
use orangui::Replay;

use crate::components::heatmap::{days_from_civil, weekday};
use crate::stats;

/// The name as block glyphs, drawn as text over the grid.
const NAME: &str = include_str!("../../assets/scotty.txt");

/// Scotty's current GitHub picture, loaded straight from GitHub.
const AVATAR: &str = "https://github.com/scadoshi.png?size=256";

/// The distance between two cells' corners, in view-box units.
const STEP: f64 = 10.0;
/// A cell's side: the kit heatmap's 11px cell at a 13px step.
const CELL: f64 = 8.5;
/// A cell's corner radius, the kit heatmap's 2px at an 11px cell.
const RADIUS: f64 = 1.6;

/// How many rings the grid flies in as, center first.
const RINGS: usize = 24;
/// How long the outermost ring waits, in milliseconds.
const RING_SPREAD_MS: f64 = 390.0;
/// How much later each busier shade lands, in milliseconds, up to 60.
const SHADE_LAG_MS: f64 = 15.0;
/// How many of the latest weeks a screen shows: a cell's step is 3.4% of the
/// screen's width, so about 29 weeks fit and the rest run off the left edge.
/// The fly-in centers on the middle of those.
const SHOWN_WEEKS: f64 = 29.0;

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
fn pos(index: usize) -> f64 {
    index as f64 * STEP
}

/// A ring, a shade and the column and row of each of its cells.
type Group = (usize, usize, Vec<(usize, usize)>);

/// The cells grouped by shade and by ring from the middle of the weeks on
/// screen; cells past the left edge all land with the last ring.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "small cell counts and a ring index from a ratio in 0..=1"
)]
fn groups(cells: &[(usize, usize, usize)], columns: usize, rows: usize) -> Vec<Group> {
    let (cx, cy) = (
        columns as f64 - 1.0 - (SHOWN_WEEKS - 1.0) / 2.0,
        (rows as f64 - 1.0) / 2.0,
    );
    let far = ((SHOWN_WEEKS - 1.0) / 2.0).hypot(cy);
    let mut groups: Vec<Group> = Vec::new();
    for &(column, row, level) in cells {
        let distance = (column as f64 - cx).hypot(row as f64 - cy) / far;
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

/// The year as an SVG, weeks left to right and weekdays down, as GitHub
/// draws it. Its width is a cell step per week, so it may run past the
/// screen; the splash keeps its right end, the latest weeks, in view.
fn grid() -> Element {
    let cells = days();
    let columns = cells
        .iter()
        .map(|c| c.0.saturating_add(1))
        .max()
        .unwrap_or(1);
    let rows = cells
        .iter()
        .map(|c| c.1.saturating_add(1))
        .max()
        .unwrap_or(1);
    let (width, height) = (pos(columns) - (STEP - CELL), pos(rows) - (STEP - CELL));
    // The fly-in's origin: the middle of the weeks on screen.
    let origin = (width - STEP * SHOWN_WEEKS / 2.0, height / 2.0);
    rsx! {
        svg {
            class: "splash-grid",
            view_box: "0 0 {width} {height}",
            style: "--weeks: {columns}; --origin: {origin.0}px {origin.1}px",
            "aria-hidden": "true",
            for (ring, level, list) in groups(&cells, columns, rows) {
                g {
                    key: "{ring}-{level}",
                    class: "splash-fly",
                    style: "--d: {delay(ring, level)}ms",
                    g { class: if level > 0 { "splash-dim" } else { "splash-track" },
                        for (column, row) in list {
                            rect {
                                class: SHADE_CLASS.get(level).copied().unwrap_or(""),
                                style: "--c: {columns.saturating_sub(column).saturating_sub(1)}; --r: {row}",
                                x: "{pos(column)}",
                                y: "{pos(row)}",
                                width: "{CELL}",
                                height: "{CELL}",
                                rx: "{RADIUS}",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The splash: the year's latest weeks on a globe's face with the picture
/// and the name flat in front of them.
/// Uses the build's snapshot only, so live numbers arriving later never
/// reshade it.
#[component]
pub(crate) fn Splash() -> Element {
    let replay = use_context::<Replay>().0();
    rsx! {
        for run in [replay] {
            div {
                key: "splash{run}",
                class: if run > 0 { "splash splash-replay" } else { "splash" },
                h1 { class: "sr-only", "Scotty Fermo" }
                {grid()}
                div { class: "splash-mark", "aria-hidden": "true",
                    img {
                        class: "splash-avatar",
                        src: AVATAR,
                        width: "256",
                        height: "256",
                        alt: "",
                    }
                    pre { class: "splash-name", "{NAME}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_fills_seven_weekday_rows() {
        let cells = days();
        assert!(cells.len() >= 365, "{}", cells.len());
        assert!(cells.iter().all(|(_, day, level)| *day < 7 && *level <= 4));
    }
}
