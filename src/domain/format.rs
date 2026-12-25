//! Polish number and date formatting, done by hand so results do not depend on
//! the phone's language.

use super::time::local;

pub const NBSP: char = '\u{a0}';
const MINUS: &str = "−";

/// Groups integer digits with non-breaking spaces; Polish leaves 4-digit numbers ungrouped.
fn group(digits: &str) -> String {
    if digits.len() <= 4 {
        return digits.to_string();
    }
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(NBSP);
        }
        grouped.push(digit);
    }
    grouped
}

fn scaled(value: i64, scale: usize, decimals: usize, plus: bool) -> String {
    let mut v = i128::from(value).abs();
    if decimals < scale {
        let d = 10_i128.pow((scale - decimals) as u32);
        v = (v + d / 2) / d;
    } else {
        v *= 10_i128.pow((decimals - scale) as u32);
    }
    let digits = format!("{v:0>width$}", width = decimals + 1);
    let (whole, fraction) = digits.split_at(digits.len() - decimals);
    let sign = match v {
        0 => "",
        _ if value < 0 => MINUS,
        _ if plus => "+",
        _ => "",
    };
    let comma = if decimals > 0 { "," } else { "" };
    format!("{sign}{}{comma}{fraction}", group(whole))
}

/// Formats an integer scaled by 10^scale with `decimals` fraction digits
/// (rounded half away from zero), decimal comma.
pub fn fmt_scaled(value: i64, scale: usize, decimals: usize) -> String {
    scaled(value, scale, decimals, false)
}

pub fn zl(gr: i64) -> String {
    format!("{}{NBSP}zł", scaled(gr, 2, 2, false))
}

/// With a plus sign when positive.
pub fn zl_signed(gr: i64) -> String {
    format!("{}{NBSP}zł", scaled(gr, 2, 2, true))
}

/// Whole złote.
pub fn zl_round(gr: i64) -> String {
    format!("{}{NBSP}zł", scaled(gr, 2, 0, false))
}

pub fn zl_round_signed(gr: i64) -> String {
    format!("{}{NBSP}zł", scaled(gr, 2, 0, true))
}

pub fn fmt_price(milli: i64) -> String {
    format!("{}{NBSP}zł/l", fmt_scaled(milli, 3, 2))
}

/// Price with full stored precision when it is not a round grosz value.
pub fn fmt_price_precise(milli: i64) -> String {
    format!("{}{NBSP}zł/l", fmt_scaled(milli, 3, if milli % 10 == 0 { 2 } else { 3 }))
}

pub fn fmt_litres(ml: i64) -> String {
    format!("{}{NBSP}l", fmt_scaled(ml, 3, 2))
}

pub fn fmt_km(m: i64, decimals: usize) -> String {
    format!("{}{NBSP}km", fmt_scaled(m, 3, decimals))
}

/// Consumption given in hundredths of l/100 km.
pub fn fmt_consumption(cl100: i64) -> String {
    format!("{}{NBSP}l/100{NBSP}km", fmt_scaled(cl100, 2, 2))
}

pub fn fmt_percent(basis_points: i64, decimals: usize) -> String {
    format!("{}{NBSP}%", fmt_scaled(basis_points, 2, decimals))
}

pub fn fmt_percent_signed(basis_points: i64) -> String {
    format!("{}{NBSP}%", scaled(basis_points, 2, 0, true))
}

/// Integer -> plain editable string with decimal comma ("3,49"), trimming trailing zeros past `min`.
pub fn to_input(value: Option<i64>, scale: usize, min: usize) -> String {
    let Some(value) = value else { return String::new() };
    let digits = format!("{:0>width$}", value.abs(), width = scale + 1);
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let mut fraction = fraction.to_string();
    while fraction.len() > min && fraction.ends_with('0') {
        fraction.pop();
    }
    let sign = if value < 0 { "-" } else { "" };
    if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole},{fraction}") }
}

const MONTHS_SHORT: [&str; 12] = ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru"];
const MONTHS_LONG: [&str; 12] = [
    "styczeń",
    "luty",
    "marzec",
    "kwiecień",
    "maj",
    "czerwiec",
    "lipiec",
    "sierpień",
    "wrzesień",
    "październik",
    "listopad",
    "grudzień",
];
const WEEKDAYS_SHORT: [&str; 7] = ["nd", "pn", "wt", "śr", "cz", "pt", "sb"];

pub fn fmt_date(ms: i64) -> String {
    format!("{} {}", fmt_day(ms), local(ms).year())
}

/// A date without its year.
pub fn fmt_day(ms: i64) -> String {
    let d = local(ms);
    format!("{} {}", d.day(), MONTHS_SHORT[d.month() as usize - 1])
}

pub fn fmt_time(ms: i64) -> String {
    local(ms).strftime("%H:%M").to_string()
}

pub fn fmt_date_time(ms: i64) -> String {
    format!(
        "{}, {}, {}",
        WEEKDAYS_SHORT[local(ms).weekday().to_sunday_zero_offset() as usize],
        fmt_date(ms),
        fmt_time(ms)
    )
}

/// "maj 26"
pub fn fmt_month(ms: i64) -> String {
    let d = local(ms);
    format!("{} {:02}", MONTHS_SHORT[d.month() as usize - 1], d.year() % 100)
}

/// "Maj 2026"
pub fn fmt_month_long(ms: i64) -> String {
    let d = local(ms);
    let name = MONTHS_LONG[d.month() as usize - 1];
    let first = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{} {}", name.chars().skip(1).collect::<String>(), d.year())
}

/// Polish plural: 1 tankowanie, 2–4 tankowania, 5+ tankowań.
pub fn plural<'a>(n: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (n, n % 10, n % 100) {
        (1, ..) => one,
        (_, 2..=4, 0..=11 | 15..) => few,
        _ => many,
    }
}
