//! The device's local time, through the C library both phone systems have.

use std::time::{SystemTime, UNIX_EPOCH};

pub const MINUTE: i64 = 60_000;
pub const DAY: i64 = 86_400_000;

unsafe extern "C" {
    fn tzset();
}

/// A moment as clocks and calendars in the device's time zone show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Local {
    pub year: i64,
    /// 0 is January.
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub milli: i64,
    /// 0 is Sunday.
    pub weekday: usize,
    /// Minutes east of UTC.
    pub offset: i64,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

pub fn local(ms: i64) -> Local {
    let seconds = ms.div_euclid(1000) as libc::time_t;
    // SAFETY: `tm` is plain data, and both pointers are valid during the calls.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        tzset();
        libc::localtime_r(&seconds, &mut tm);
        tm
    };
    Local {
        year: i64::from(tm.tm_year) + 1900,
        month: tm.tm_mon.into(),
        day: tm.tm_mday.into(),
        hour: tm.tm_hour.into(),
        minute: tm.tm_min.into(),
        second: tm.tm_sec.into(),
        milli: ms.rem_euclid(1000),
        weekday: tm.tm_wday as usize,
        offset: tm.tm_gmtoff as i64 / 60,
    }
}

/// The moment a local clock shows this. Days and months past the end carry
/// over: day 32 of January is the first of February.
pub fn from_local(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> i64 {
    // SAFETY: `tm` is plain data, and the pointer is valid during the call.
    let seconds = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        tm.tm_year = (year - 1900) as i32;
        tm.tm_mon = month as i32;
        tm.tm_mday = day as i32;
        tm.tm_hour = hour as i32;
        tm.tm_min = minute as i32;
        // Let the system find out about daylight saving time.
        tm.tm_isdst = -1;
        libc::mktime(&mut tm)
    };
    seconds as i64 * 1000
}

/// The moment a clock in UTC shows this; days carry over like in [`from_local`].
pub fn from_utc(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> i64 {
    // Days since 1970 by the civil calendar, with years that start in March.
    let (y, m) = (year + month.div_euclid(12), month.rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let day_of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5;
    let days = era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468;
    (days + day - 1) * DAY + (hour * 60 + minute) * MINUTE
}

pub fn start_of_day(ms: i64) -> i64 {
    let d = local(ms);
    from_local(d.year, d.month, d.day, 0, 0)
}

pub fn add_days(ms: i64, days: i64) -> i64 {
    let d = local(ms);
    from_local(d.year, d.month, d.day + days, d.hour, d.minute)
}

pub fn start_of_month(ms: i64, offset: i64) -> i64 {
    let d = local(ms);
    from_local(d.year, d.month + offset, 1, 0, 0)
}

pub fn start_of_year(ms: i64, offset: i64) -> i64 {
    from_local(local(ms).year + offset, 0, 1, 0, 0)
}
