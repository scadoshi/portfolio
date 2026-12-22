//! Home's first screen: the real contribution grid, a year of days in
//! calendar order fit to the screen, with the block-letter name laid over
//! it. The grid is a graphic only: no hover, no dates, no numbers.
//!
//! The cells fly in from the grid's center on the first visit of a session
//! (the shell's script adds `splash-play` to the document), then the name
//! arrives and the grid dims so the name reads. Without that class, under
//! reduced motion or with no script, the settled state shows.

use dioxus::prelude::*;
use orangui::Replay;

use crate::components::heatmap::{days_from_civil, weekday};
use crate::stats;

/// The name as block glyphs, drawn as text over the grid.
const NAME: &str = include_str!("../../assets/scotty.txt");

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

/// Which way the weeks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    /// Weeks left to right, weekdays down, as GitHub draws it.
    Across,
    /// Weeks top to bottom, weekdays across, for a portrait screen.
    Down,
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
fn pos(index: usize) -> f64 {
    index as f64 * STEP
}

/// A ring, a shade and the column and row of each of its cells.
type Group = (usize, usize, Vec<(usize, usize)>);

/// The cells grouped by ring from the center and by shade.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "small cell counts and a ring index from a ratio in 0..=1"
)]
fn groups(cells: &[(usize, usize, usize)], columns: usize, rows: usize) -> Vec<Group> {
    let (cx, cy) = ((columns as f64 - 1.0) / 2.0, (rows as f64 - 1.0) / 2.0);
    let far = cx.hypot(cy).max(1.0);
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

const SHADE_CLASS: [&str; 5] = ["splash-empty", "heat-1", "heat-2", "heat-3", "heat-4"];

/// The year as an SVG, across or turned.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "ring and shade indexes are tiny"
)]
fn grid(turn: Turn, class: &'static str) -> Element {
    let cells: Vec<(usize, usize, usize)> = days()
        .into_iter()
        .map(|(week, day, level)| match turn {
            Turn::Across => (week, day, level),
            Turn::Down => (day, week, level),
        })
        .collect();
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
    rsx! {
        svg {
            class: "splash-grid {class}",
            view_box: "0 0 {width} {height}",
            "aria-hidden": "true",
            for (ring, level, list) in groups(&cells, columns, rows) {
                g {
                    key: "{ring}-{level}",
                    class: "splash-fly",
                    style: "--d: {ring as f64 * RING_SPREAD_MS / (RINGS - 1) as f64 + level as f64 * SHADE_LAG_MS}ms",
                    g { class: if level > 0 { "splash-dim" } else { "splash-track" },
                        for (column, row) in list {
                            rect {
                                class: SHADE_CLASS.get(level).copied().unwrap_or(""),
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

/// The splash: the year's grid fit to the screen with the name over it.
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
                {grid(Turn::Across, "splash-across")}
                {grid(Turn::Down, "splash-down")}
                pre { class: "splash-name", "aria-hidden": "true", "{NAME}" }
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
