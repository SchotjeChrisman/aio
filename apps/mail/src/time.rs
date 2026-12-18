//! Dates as the screens show them, without a date crate: RFC 3339 in, short labels out,
//! in one fixed UTC offset.

const SECONDS_PER_DAY: i64 = 86_400;
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// Older than this many days, a date shows the day of the month instead of the weekday.
const WEEKDAY_DAYS: i64 = 6;

/// "2026-12-14T09:41:00+01:00" (fraction optional, `Z` for UTC) to Unix seconds.
pub fn parse_rfc3339(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    if !matches!(bytes[10], b'T' | b't' | b' ') {
        return None;
    }
    let year = number(text, 0..4)?;
    let month = number(text, 5..7)?;
    let day = number(text, 8..10)?;
    let (hour, minute, second) = (number(text, 11..13)?, number(text, 14..16)?, number(text, 17..19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let zone = skip_fraction(&text[19..])?;
    let offset = match zone {
        "Z" | "z" => 0,
        _ => parse_zone(zone)?,
    };
    let local = days_from_civil(year, month, day) * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second;
    Some(local - offset)
}

/// "+0100" (as `date +%z` prints it) to seconds east of UTC.
pub fn parse_utc_offset(text: &str) -> Option<i64> {
    let text = text.trim();
    if text.len() != 5 {
        return None;
    }
    parse_zone(&format!("{}:{}", &text[..3], &text[3..]))
}

/// How a mail's time reads in a list: the time today, the weekday within the last week,
/// else the date, with the year when it is not this one.
pub fn label(at: i64, now: i64, utc_offset: i64) -> String {
    let (local_at, local_now) = (at + utc_offset, now + utc_offset);
    let (day_at, day_now) = (local_at.div_euclid(SECONDS_PER_DAY), local_now.div_euclid(SECONDS_PER_DAY));
    let days_ago = day_now - day_at;
    if days_ago == 0 {
        let seconds = local_at.rem_euclid(SECONDS_PER_DAY);
        return format!("{:02}:{:02}", seconds / 3600, seconds % 3600 / 60);
    }
    if (1..=WEEKDAY_DAYS).contains(&days_ago) {
        return WEEKDAYS[(day_at + 4).rem_euclid(7) as usize].to_string();
    }
    let (year, month, day) = civil_from_days(day_at);
    let (this_year, _, _) = civil_from_days(day_now);
    let month = MONTHS[(month - 1) as usize];
    if year == this_year { format!("{day} {month}") } else { format!("{day} {month} {year}") }
}

fn number(text: &str, range: std::ops::Range<usize>) -> Option<i64> {
    let digits = text.get(range)?;
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn skip_fraction(rest: &str) -> Option<&str> {
    let Some(fraction) = rest.strip_prefix('.') else {
        return Some(rest);
    };
    let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 { None } else { Some(&fraction[digits..]) }
}

/// "+01:00" to seconds east of UTC.
fn parse_zone(zone: &str) -> Option<i64> {
    let bytes = zone.as_bytes();
    if bytes.len() != 6 || bytes[3] != b':' {
        return None;
    }
    let sign = match bytes[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let (hours, minutes) = (number(zone, 1..3)?, number(zone, 4..6)?);
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign * (hours * 3600 + minutes * 60))
}

/// Days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3600;
    /// Monday 2026-12-14 12:00 UTC.
    const NOW: i64 = 1_797_249_600;

    #[test]
    fn parses_rfc3339_with_offsets_and_fractions() {
        assert_eq!(parse_rfc3339("2026-12-14T12:00:00Z"), Some(NOW));
        assert_eq!(parse_rfc3339("2026-12-14T13:00:00+01:00"), Some(NOW));
        assert_eq!(parse_rfc3339("2026-12-14T07:30:00.250-04:30"), Some(NOW));
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("2024-02-29T00:00:00Z"), Some(1_709_164_800));
    }

    #[test]
    fn refuses_what_is_not_rfc3339() {
        for text in ["", "2026-12-14", "2026-12-14T12:00:00", "2026-13-01T00:00:00Z", "2026-12-14T12:00:00+0100", "2026-12-14T12:00:00.Z", "Mon, 14 Dec 2026 12:00:00 +0000"] {
            assert_eq!(parse_rfc3339(text), None, "{text}");
        }
    }

    #[test]
    fn parses_the_offset_date_prints() {
        assert_eq!(parse_utc_offset("+0100\n"), Some(HOUR));
        assert_eq!(parse_utc_offset("-0930"), Some(-(9 * HOUR + 30 * 60)));
        assert_eq!(parse_utc_offset("CET"), None);
    }

    #[test]
    fn labels_today_by_time_in_the_offset() {
        assert_eq!(label(NOW - 3 * HOUR + 41 * 60, NOW, HOUR), "10:41");
        assert_eq!(label(NOW + 11 * HOUR + 30 * 60, NOW, 0), "23:30");
    }

    #[test]
    fn the_offset_decides_which_day_it_is() {
        let late_sunday_utc = NOW - 12 * HOUR - 30 * 60;

        assert_eq!(label(late_sunday_utc, NOW, 0), "Sun");
        assert_eq!(label(late_sunday_utc, NOW, HOUR), "00:30");
    }

    #[test]
    fn labels_the_last_week_by_weekday_and_older_by_date() {
        let day = 24 * HOUR;

        assert_eq!(label(NOW - day, NOW, 0), "Sun");
        assert_eq!(label(NOW - 6 * day, NOW, 0), "Tue");
        assert_eq!(label(NOW - 7 * day, NOW, 0), "7 Dec");
        assert_eq!(label(NOW - 400 * day, NOW, 0), "9 Nov 2025");
        assert_eq!(label(NOW + 2 * day, NOW, 0), "16 Dec");
    }

    #[test]
    fn days_and_dates_convert_both_ways() {
        for (days, date) in [(0, (1970, 1, 1)), (-1, (1969, 12, 31)), (19_782, (2024, 2, 29)), (20_801, (2026, 12, 14))] {
            assert_eq!(civil_from_days(days), date);
            assert_eq!(days_from_civil(date.0, date.1, date.2), days);
        }
    }
}
