//! Days and weekdays of `YYYY-MM-DD` dates, which the splash lays its grid out by.

/// Days since 1970-01-01 for a `YYYY-MM-DD` date, or `None` when it does not
/// parse or its year is outside 0 to 9999. Howard Hinnant's days-from-civil,
/// which needs no calendar crate.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the year is held to 0..=9999 and the month and day to their calendar ranges, so every product stays far inside i64"
)]
pub(crate) fn days_from_civil(date: &str) -> Option<i64> {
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
pub(crate) fn weekday(days: i64) -> i64 {
    days.saturating_add(4).rem_euclid(7)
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
}
