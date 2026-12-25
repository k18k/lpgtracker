//! Moments are milliseconds since 1970; calendars and clocks follow the device's time zone.

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, ZonedDateTime};

pub const MINUTE: i64 = 60_000;
pub const DAY: i64 = 86_400_000;

pub fn now() -> i64 {
    Timestamp::now().as_millisecond()
}

/// A moment as clocks and calendars in the device's time zone show it.
pub fn local(ms: i64) -> ZonedDateTime {
    Timestamp::from_millisecond(ms).unwrap_or_default().to_zoned_datetime(TimeZone::system())
}

/// The moment a local clock shows this.
pub fn moment(at: impl Into<DateTime>) -> i64 {
    at.into().to_zoned_datetime(TimeZone::system()).map_or(0, |at| at.timestamp().as_millisecond())
}

pub fn start_of_day(ms: i64) -> i64 {
    moment(local(ms).date())
}

pub fn add_days(ms: i64, days: i64) -> i64 {
    moment(local(ms).datetime().saturating_add(days.days()))
}

pub fn start_of_month(ms: i64, offset: i64) -> i64 {
    moment(local(ms).date().first_of_month().saturating_add(offset.months()))
}

pub fn start_of_year(ms: i64, offset: i64) -> i64 {
    moment(local(ms).date().first_of_year().saturating_add(offset.years()))
}

/// Reads ISO 8601; a time without a zone is local, a date alone is its first moment.
pub fn parse_iso(text: &str) -> Option<i64> {
    let text = text.trim();
    if let Ok(moment) = text.parse::<Timestamp>() {
        return Some(moment.as_millisecond());
    }
    text.parse::<DateTime>().or_else(|_| text.parse::<Date>().map(DateTime::from)).ok().map(moment)
}

/// ISO 8601 in local time with its offset, e.g. 2026-10-21T14:32:00.000+02:00
pub fn iso_local(ms: i64) -> String {
    local(ms).strftime("%Y-%m-%dT%H:%M:%S%.3f%:z").to_string()
}
