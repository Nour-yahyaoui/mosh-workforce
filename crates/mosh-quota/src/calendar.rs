//! Calendar days, in the operator's timezone.
//!
//! A daily grant has to reset at *the user's* midnight, not at UTC's. Tunisia observes
//! UTC+1 all year and has not used daylight saving since 2008, so the offset is a
//! constant here rather than a timezone database. That is a deliberate simplification:
//! pulling in a tz database to add one hour would not be worth the dependency.
//!
//! Dates are handled as `YYYY-MM-DD` strings and day numbers, so the only arithmetic is
//! integer arithmetic — no clock, no locale, and fully testable.

/// Seconds east of UTC. Tunisia: UTC+1, no daylight saving since 2008.
pub const OFFSET_SECONDS: i64 = 3600;

const SECONDS_PER_DAY: i64 = 86_400;

/// Days since 1970-01-01 for a proleptic Gregorian date.
///
/// Howard Hinnant's `days_from_civil`: shift the year to start in March so the leap day
/// lands at the end of the year, then derive the day from a fixed 400-year cycle.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year =
        (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The Gregorian date for a day number since 1970-01-01 (`civil_from_days`).
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month = if month_prime < 10 { month_prime + 3 } else { month_prime - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// The date string a moment belongs to in the operator's timezone.
pub fn local_date(unix_seconds: i64) -> String {
    let shifted = unix_seconds + OFFSET_SECONDS;
    let days = shifted.div_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// When the current day's grant runs out: the next local midnight, as a UTC date string.
pub fn resets_at(unix_seconds: i64) -> String {
    let shifted = unix_seconds + OFFSET_SECONDS;
    let days = shifted.div_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days + 1);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Seconds until the next local midnight. Used to tell the user how long to wait.
pub fn seconds_until_reset(unix_seconds: i64) -> i64 {
    let shifted = unix_seconds + OFFSET_SECONDS;
    SECONDS_PER_DAY - shifted.rem_euclid(SECONDS_PER_DAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates_round_trip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2026-12-08 is 20,795 days after the epoch (checked against the calendar).
        assert_eq!(days_from_civil(2026, 12, 8), 20_795);
        assert_eq!(civil_from_days(20_795), (2026, 12, 8));
    }

    #[test]
    fn leap_days_are_handled_on_both_sides_of_the_march_shift() {
        assert_eq!(days_from_civil(2024, 2, 29) + 1, days_from_civil(2024, 3, 1));
        assert_eq!(
            days_from_civil(2100, 2, 28) + 1,
            days_from_civil(2100, 3, 1),
            "2100 is not a leap year"
        );
        assert_eq!(
            days_from_civil(2000, 2, 28) + 1,
            days_from_civil(2000, 2, 29),
            "2000 is a leap year"
        );
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
    }

    #[test]
    fn a_utc_evening_belongs_to_the_next_local_day() {
        // 2026-12-08T23:30:00Z is already 2026-12-09 00:30 in Tunis.
        let utc = days_from_civil(2026, 12, 8) * SECONDS_PER_DAY + 23 * 3600 + 30 * 60;
        assert_eq!(local_date(utc), "2026-12-09");
        // 22:30Z is still the same local day.
        assert_eq!(local_date(utc - 3600), "2026-12-08");
    }

    #[test]
    fn the_reset_is_the_next_local_midnight() {
        // Local noon is 11:00Z, because Tunisia is one hour ahead of UTC.
        let local_noon = days_from_civil(2026, 12, 8) * SECONDS_PER_DAY + 11 * 3600;
        assert_eq!(local_date(local_noon), "2026-12-08");
        assert_eq!(resets_at(local_noon), "2026-12-09");
        assert_eq!(seconds_until_reset(local_noon), 12 * 3600);
        // One second before local midnight, the reset is one second away.
        let almost = days_from_civil(2026, 12, 9) * SECONDS_PER_DAY - 1 - OFFSET_SECONDS;
        assert_eq!(local_date(almost), "2026-12-08");
        assert_eq!(seconds_until_reset(almost), 1);
        assert_eq!(resets_at(almost), "2026-12-09");
    }

    #[test]
    fn year_boundaries_roll_forward() {
        let new_years_eve = days_from_civil(2026, 12, 31) * SECONDS_PER_DAY + 20 * 3600;
        assert_eq!(resets_at(new_years_eve), "2027-01-01");
    }
}
