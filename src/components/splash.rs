//! Home's first screen: the name drawn in cells over a field of cells, each
//! field cell shaded by one day of the last year of commits. The commits only
//! shade cells and set timing; no cell shows a number, a date or a hover.
//!
//! The field flies in from its center on the first visit of a session (the
//! shell's script adds `splash-play` to the document), the name sweeps in last
//! and the field dims to a quiet texture. Without that class, under reduced
//! motion or with no script, the settled state shows.

use std::sync::LazyLock;

use dioxus::prelude::*;
use orangui::Replay;
use serde::Deserialize;

/// The build's snapshot, read again here for each day's count, which the
/// shared calendar type leaves out.
const SNAPSHOT: &str = include_str!("../stats.json");

/// The part of the snapshot the splash reads.
#[derive(Debug, Deserialize)]
struct Snapshot {
    calendar: Option<Calendar>,
}

/// The year of days, oldest first.
#[derive(Debug, Deserialize)]
struct Calendar {
    days: Vec<Day>,
}

/// One day's contributions.
#[derive(Debug, Deserialize)]
struct Day {
    count: u32,
}

/// Each day's shade, worked out once.
static LEVELS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    serde_json::from_str::<Snapshot>(SNAPSHOT)
        .ok()
        .and_then(|snapshot| snapshot.calendar)
        .map_or_else(Vec::new, |calendar| shades(&calendar.days))
});

/// The name as block glyphs: `▉` is a full cell, `▎` the bevel at its edge.
const NAME: &str = include_str!("../../assets/scotty.txt");
/// The name's width in cells, its longest line.
const NAME_COLUMNS: usize = 48;
/// The name's height in cells.
const NAME_ROWS: usize = 11;

/// The distance between two cells' corners, in view-box units.
const STEP: f64 = 10.0;
/// A cell's side: 19px of a 22px step, as the kit heatmap draws its cells.
const CELL: f64 = 8.6;
/// A cell's corner radius, the kit heatmap's 3px at a 22px step.
const RADIUS: f64 = 1.4;

/// How many rings the field flies in as, center first.
const RINGS: usize = 24;
/// How long the outermost ring waits, in milliseconds.
const RING_SPREAD_MS: f64 = 390.0;
/// How much later each busier shade lands, in milliseconds, up to 60.
const SHADE_LAG_MS: f64 = 15.0;

/// A field's size in cells. The wide one runs full bleed on a laptop with
/// the name across about three quarters of it; the narrow one fills a phone
/// with the name across nearly all 54 columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Field {
    columns: usize,
    rows: usize,
}

const WIDE: Field = Field {
    columns: 66,
    rows: 27,
};
const NARROW: Field = Field {
    columns: 54,
    rows: 60,
};

/// What a name cell draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Full,
    Bevel,
}

/// The name's cells, by row and column.
fn name_cells() -> Vec<(usize, usize, Glyph)> {
    let mut cells = Vec::new();
    for (row, line) in NAME.lines().enumerate() {
        for (column, ch) in line.chars().enumerate() {
            let glyph = match ch {
                '▉' => Glyph::Full,
                '▎' => Glyph::Bevel,
                _ => continue,
            };
            cells.push((row, column, glyph));
        }
    }
    cells
}

/// Each day's shade from 0 (no commits) to 4, by its count's quartile among
/// the year's days with commits. GitHub's own levels put most of the year at
/// level 1, which would draw the field in one shade.
fn shades(days: &[Day]) -> Vec<usize> {
    let mut counts: Vec<u32> = days
        .iter()
        .map(|day| day.count)
        .filter(|c| *c > 0)
        .collect();
    counts.sort_unstable();
    let at = |part: usize| {
        let index = counts.len().saturating_mul(part) / 4;
        counts
            .get(index.min(counts.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0)
    };
    let (q1, q2, q3) = (at(1), at(2), at(3));
    days.iter()
        .map(|day| match day.count {
            0 => 0,
            c if c <= q1 => 1,
            c if c <= q2 => 2,
            c if c <= q3 => 3,
            _ => 4,
        })
        .collect()
}

/// A rect for one cell at `column`, `row`.
fn cell(column: usize, row: usize, class: &'static str) -> Element {
    let (x, y) = (pos(column), pos(row));
    rsx! {
        rect { class, x: "{x}", y: "{y}", width: "{CELL}", height: "{CELL}", rx: "{RADIUS}" }
    }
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

/// The field's cells grouped by ring and shade, each group with its delay.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "small cell counts and a ring index from a ratio in 0..=1"
)]
fn field_groups(field: Field, levels: &[usize]) -> Vec<Group> {
    let name = name_cells();
    let (ox, oy) = offset(field);
    let covered = |column: usize, row: usize| {
        name.iter()
            .any(|(r, c, _)| r.saturating_add(oy) == row && c.saturating_add(ox) == column)
    };
    let (cx, cy) = (
        (field.columns as f64 - 1.0) / 2.0,
        (field.rows as f64 - 1.0) / 2.0,
    );
    let far = cx.hypot(cy).max(1.0);
    let mut groups: Vec<Group> = Vec::new();
    let days = levels.len().max(1);
    for row in 0..field.rows {
        for column in 0..field.columns {
            if covered(column, row) {
                continue;
            }
            let index = row.saturating_mul(field.columns).saturating_add(column);
            let level = levels
                .get(index.checked_rem(days).unwrap_or(0))
                .copied()
                .unwrap_or(0);
            let distance = (column as f64 - cx).hypot(row as f64 - cy) / far;
            let ring = ((distance * (RINGS - 1) as f64).round() as usize).min(RINGS - 1);
            match groups
                .iter_mut()
                .find(|(r, l, _)| *r == ring && *l == level)
            {
                Some((_, _, cells)) => cells.push((column, row)),
                None => groups.push((ring, level, vec![(column, row)])),
            }
        }
    }
    groups.sort_by_key(|(ring, level, _)| (*ring, *level));
    groups
}

/// Where the name's top left cell sits in a field.
fn offset(field: Field) -> (usize, usize) {
    (
        field.columns.saturating_sub(NAME_COLUMNS) / 2,
        field.rows.saturating_sub(NAME_ROWS) / 2,
    )
}

const SHADE_CLASS: [&str; 5] = ["splash-empty", "heat-1", "heat-2", "heat-3", "heat-4"];
const FLASH_CLASS: [&str; 5] = ["", "f1", "f2", "f3", "f4"];

/// One field as an SVG.
fn field_svg(field: Field, class: &'static str, levels: &[usize]) -> Element {
    let width = pos(field.columns);
    let height = pos(field.rows);
    let groups = field_groups(field, levels);
    let (ox, oy) = offset(field);
    let days = levels.len().max(1);
    let mut columns: Vec<Vec<(usize, usize, Glyph, usize)>> = vec![Vec::new(); NAME_COLUMNS];
    for (row, column, glyph) in name_cells() {
        let (x, y) = (column.saturating_add(ox), row.saturating_add(oy));
        let index = y.saturating_mul(field.columns).saturating_add(x);
        let level = levels
            .get(index.checked_rem(days).unwrap_or(0))
            .copied()
            .unwrap_or(0);
        if let Some(cells) = columns.get_mut(column) {
            cells.push((x, y, glyph, level));
        }
    }
    rsx! {
        svg {
            class: "splash-field {class}",
            view_box: "0 0 {width} {height}",
            "aria-hidden": "true",
            for (ring, level, cells) in groups {
                g {
                    key: "{ring}-{level}",
                    class: "splash-fly",
                    style: "--d: {ring as f64 * RING_SPREAD_MS / (RINGS - 1) as f64 + level as f64 * SHADE_LAG_MS}ms",
                    g { class: if level > 0 { "splash-dim" } else { "splash-track" },
                        for (column, row) in cells {
                            {cell(column, row, SHADE_CLASS.get(level).copied().unwrap_or(""))}
                        }
                    }
                }
            }
            for (i, cells) in columns.into_iter().enumerate() {
                g { key: "n{i}", class: "splash-col", style: "--i: {i}",
                    for (x, y, glyph, level) in cells {
                        rect {
                            class: match glyph {
                                Glyph::Full => "nm",
                                Glyph::Bevel => "nm nm-bevel",
                            },
                            "data-f": FLASH_CLASS.get(level).copied().unwrap_or(""),
                            x: "{pos(x)}",
                            y: "{pos(y)}",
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

/// The splash: the name in cells over the commits field, wide and narrow.
/// Uses the build's snapshot only, so the live numbers arriving later never
/// reshade it.
#[component]
pub(crate) fn Splash() -> Element {
    let replay = use_context::<Replay>().0();
    let levels: &[usize] = &LEVELS;
    rsx! {
        for run in [replay] {
            div {
                key: "splash{run}",
                class: if run > 0 { "splash splash-replay" } else { "splash" },
                h1 { class: "sr-only", "Scotty Fermo" }
                {field_svg(WIDE, "splash-wide", levels)}
                {field_svg(NARROW, "splash-narrow", levels)}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_fits_both_fields() {
        let cells = name_cells();
        assert_eq!(cells.len(), 262, "159 full and 103 bevel glyphs");
        for field in [WIDE, NARROW] {
            let (ox, oy) = offset(field);
            assert!(
                cells
                    .iter()
                    .all(|(r, c, _)| c + ox < field.columns && r + oy < field.rows)
            );
        }
    }
}
