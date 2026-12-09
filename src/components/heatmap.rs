use dioxus::prelude::*;
use orangui::{
    ChartTip, HEAT_CELL, HEAT_ROWS, HeatCell, HeatGrid, HeatHit, HeatWeekdays, Replay, heat_span,
    with_separators,
};

use crate::components::chart::{self, Tip};
use crate::stats::{self, Day};

/// Room on the left for the weekday labels.
const LEFT: f64 = 34.0;
/// Where the grid starts, under the month labels.
const TOP: f64 = 14.0;

/// Days since 1970-01-01 for a `YYYY-MM-DD` date, or `None` when it does not
/// parse or its year is outside 0 to 9999. Howard Hinnant's days-from-civil,
/// which needs no calendar crate.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the year is held to 0..=9999 and the month and day to their calendar ranges, so every product stays far inside i64"
)]
fn days_from_civil(date: &str) -> Option<i64> {
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    if !(0..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// 0 for Sunday through 6 for Saturday. 1970-01-01 was a Thursday.
fn weekday(days: i64) -> i64 {
    days.saturating_add(4).rem_euclid(7)
}

/// `1 contribution`, `4,321 contributions`.
fn contributions(count: u32) -> String {
    if count == 1 {
        "1 contribution".to_string()
    } else {
        format!("{} contributions", with_separators(u64::from(count)))
    }
}

/// `Jun 10, 2026` for `2026-06-10`, or the date as given when it does not
/// parse.
fn short_date(date: &str) -> String {
    let month = date.get(5..7).and_then(chart::month_name);
    let day = date.get(8..10).and_then(|day| day.parse::<u8>().ok());
    match (month, day, date.get(..4)) {
        (Some(month), Some(day), Some(year)) => format!("{month} {day}, {year}"),
        _ => date.to_string(),
    }
}

/// Columns a month label needs before the next one, so two never touch.
const LABEL_SPAN: usize = 3;

/// A month label and the grid column it sits over.
struct Month {
    column: usize,
    name: &'static str,
}

/// Where each day sits: columns are weeks starting on Sunday, rows are
/// weekdays, like GitHub's own grid. A month label marks the first column
/// whose first day falls in a new month, unless the next month starts within
/// `LABEL_SPAN` columns, which is how a year's partial first month goes unlabeled.
fn layout(days: &[Day]) -> (Vec<(HeatCell, u32)>, Vec<Month>) {
    let Some(first) = days.first().and_then(|day| days_from_civil(&day.date)) else {
        return (Vec::new(), Vec::new());
    };
    let first_sunday = first.saturating_sub(weekday(first));
    let mut cells = Vec::with_capacity(days.len());
    let mut months: Vec<Month> = Vec::new();
    let mut last_month = None;
    for day in days {
        let Some(serial) = days_from_civil(&day.date) else {
            continue;
        };
        let column = usize::try_from(serial.saturating_sub(first_sunday) / 7).unwrap_or(0);
        let row = usize::try_from(weekday(serial)).unwrap_or(0);
        let month = day.date.get(5..7).unwrap_or("");
        if row == 0 && Some(month) != last_month {
            if let Some(name) = chart::month_name(month) {
                if months
                    .last()
                    .is_some_and(|previous| column < previous.column.saturating_add(LABEL_SPAN))
                {
                    months.pop();
                }
                months.push(Month { column, name });
            }
            last_month = Some(month);
        }
        let cell = HeatCell {
            column,
            row,
            level: day.level.min(4),
            peak: false,
            key: day.date.clone(),
        };
        cells.push((cell, day.count));
    }
    (cells, months)
}

/// The last year of contributions on GitHub as the profile's grid, drawn from
/// the same snapshot the numbers use. Renders nothing without one. Hovering
/// or tapping a cell shows its date in a floating chip.
#[component]
pub fn Heatmap() -> Element {
    let live = use_context::<stats::Live>();
    let mut tip: Signal<Option<Tip>> = use_signal(|| None);
    let run = use_context::<Replay>().0;
    let live = live.read();
    let Some((calendar, source)) = stats::calendar(live.as_ref()) else {
        return rsx! {};
    };
    let (counted, months) = layout(&calendar.days);
    let Some(columns) = counted
        .iter()
        .map(|(cell, _)| cell.column.saturating_add(1))
        .max()
    else {
        return rsx! {};
    };
    let width = LEFT + heat_span(columns);
    let height = TOP + heat_span(HEAT_ROWS);
    let dates: Vec<String> = counted
        .iter()
        .map(|(cell, _)| short_date(&cell.key))
        .collect();
    let grid: Vec<HeatCell> = counted.into_iter().map(|(cell, _)| cell).collect();
    let total = contributions(calendar.total);
    let caption = match &source {
        stats::Source::Live => format!("{total} in the last year across all of GitHub"),
        stats::Source::AsOf(day) => format!("{total} in the year to {day} across all of GitHub"),
    };
    let show = move |hit: HeatHit| {
        if let Some(date) = dates.get(hit.index) {
            chart::show(
                tip,
                date.clone(),
                (hit.x + HEAT_CELL / 2.0 - LEFT) / (width - LEFT) * 100.0,
                hit.y / height * 100.0,
            );
        }
    };
    let (enter, tap) = (show.clone(), show);

    rsx! {
        div { class: "heatmap", "data-reveal": "true",
            div { class: "chart-plot", onmouseleave: move |_| tip.set(None),
                // Keyed on the replay count: a new key is a new SVG, and the
                // grid's sweep starts over.
                for run in [run()] {
                    svg {
                        key: "run{run}",
                        class: "heat-grid",
                        view_box: "0 0 {width} {height}",
                        role: "img",
                        "aria-label": "{caption}",
                        HeatWeekdays {
                            labels: vec![(1, "Mon".to_owned()), (3, "Wed".to_owned()), (5, "Fri".to_owned())],
                            top: TOP,
                        }
                        for month in months.iter() {
                            text {
                                key: "m{month.column}",
                                class: "heat-label",
                                x: "{LEFT + heat_span(month.column)}",
                                y: "{TOP - 5.0}",
                                "{month.name}"
                            }
                        }
                        HeatGrid {
                            cells: grid.clone(),
                            left: LEFT,
                            top: TOP,
                            on_enter: enter.clone(),
                            on_tap: tap.clone(),
                        }
                    }
                }
                if let Some(tip) = tip() {
                    ChartTip { text: tip.text, left: tip.left, top: tip.top, class: "tag tag-p1 heat-float" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_turn_into_days_and_weekdays() {
        assert_eq!(days_from_civil("1970-01-01"), Some(0));
        assert_eq!(weekday(0), 4, "a Thursday");
        assert_eq!(
            days_from_civil("2026-10-01").map(weekday),
            Some(4),
            "a Thursday"
        );
        assert_eq!(
            days_from_civil("2026-09-27").map(weekday),
            Some(0),
            "a Sunday"
        );
        assert_eq!(days_from_civil("2024-02-29"), Some(19_782));
        assert_eq!(days_from_civil("2026-13-01"), None);
        assert_eq!(days_from_civil("soon"), None);
    }

    #[test]
    fn a_year_outside_the_calendar_is_no_date() {
        assert_eq!(days_from_civil("9999-12-31"), Some(2_932_896));
        assert_eq!(days_from_civil("10000-01-01"), None);
        assert_eq!(days_from_civil("99999999999999999-01-01"), None);
        assert_eq!(days_from_civil("-1-01-01"), None);
    }

    #[test]
    fn the_grid_starts_on_the_first_days_sunday_and_marks_months() {
        let day = |date: &str, level| Day {
            date: date.to_string(),
            count: u32::from(level),
            level,
        };
        // 2026-09-30 is a Wednesday, so the first column starts on Sunday the
        // 27th and the Thursday after lands in the same column; Sunday the 4th
        // opens the next one, and October's label goes on it.
        let days = [
            day("2026-09-30", 1),
            day("2026-10-01", 2),
            day("2026-10-04", 3),
            day("2026-10-11", 0),
        ];
        let (cells, months) = layout(&days);
        let placed: Vec<(usize, usize, u8)> = cells
            .iter()
            .map(|(cell, _)| (cell.column, cell.row, cell.level))
            .collect();
        assert_eq!(placed, [(0, 3, 1), (0, 4, 2), (1, 0, 3), (2, 0, 0)]);
        let labels: Vec<(usize, &str)> = months
            .iter()
            .map(|month| (month.column, month.name))
            .collect();
        assert_eq!(
            labels,
            [(1, "Oct")],
            "September's partial column goes unlabeled"
        );
    }

    #[test]
    fn a_partial_first_month_gives_its_label_up_to_the_next() {
        let day = |date: &str| Day {
            date: date.to_string(),
            count: 0,
            level: 0,
        };
        // Sunday 2026-09-27 opens September's only column; October starts the
        // very next column, so "Sep" would sit on top of "Oct".
        let days = [
            day("2026-09-27"),
            day("2026-10-04"),
            day("2026-10-11"),
            day("2026-10-18"),
            day("2026-10-25"),
            day("2026-11-01"),
        ];
        let (_, months) = layout(&days);
        let labels: Vec<(usize, &str)> = months
            .iter()
            .map(|month| (month.column, month.name))
            .collect();
        assert_eq!(labels, [(1, "Oct"), (5, "Nov")]);
    }

    #[test]
    fn readout_tags_count_and_date_the_way_they_read() {
        assert_eq!(contributions(1), "1 contribution");
        assert_eq!(contributions(0), "0 contributions");
        assert_eq!(contributions(4321), "4,321 contributions");
        assert_eq!(short_date("2026-06-10"), "Jun 10, 2026");
        assert_eq!(short_date("soon"), "soon");
    }

    #[test]
    fn a_level_past_four_is_drawn_as_four() {
        let days = [Day {
            date: "2026-10-04".to_string(),
            count: 99,
            level: 9,
        }];
        let (cells, _) = layout(&days);
        assert_eq!(cells[0].0.level, 4);
    }
}
