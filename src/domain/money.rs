//! Exact money arithmetic.
//!
//! Hypothetical petrol cost = metres × ml/100km × milli-zł/l, which is an integer in
//! units of 1e-9 grosz ("nano-grosze"). Totals are summed in that exact unit and
//! rounded to whole grosze only once, at the edge (display, per-entry results).

pub const NANO_PER_GR: i128 = 1_000_000_000;

/// Exact amount in nano-grosze.
pub type Exact = i128;

pub fn exact_from_gr(gr: i64) -> Exact {
    Exact::from(gr) * NANO_PER_GR
}

pub fn hypothetical_petrol(distance_m: i64, ref_ml100: i64, petrol_price_milli: i64) -> Exact {
    Exact::from(distance_m) * Exact::from(ref_ml100) * Exact::from(petrol_price_milli)
}

/// Divides and rounds half away from zero.
pub fn div_round(n: i128, d: i128) -> i128 {
    let quotient = (n.abs() + d.abs() / 2) / d.abs();
    if (n < 0) != (d < 0) { -quotient } else { quotient }
}

pub fn round_to_gr(exact: Exact) -> i64 {
    div_round(exact, NANO_PER_GR) as i64
}

/// `a / b * scale`, rounded; 0 when there is nothing to divide by.
pub fn ratio(a: i128, b: i128, scale: i128) -> i64 {
    if b == 0 { 0 } else { div_round(a * scale, b) as i64 }
}

/// Amount paid for `volume_ml` at `price_milli`, rounded to grosze like a pump does.
pub fn cost_from_price(volume_ml: i64, price_milli: i64) -> i64 {
    div_round(i128::from(volume_ml) * i128::from(price_milli), 10_000) as i64
}

/// Unit price in milli-zł/l from a paid amount and volume.
pub fn price_from_cost(cost_gr: i64, volume_ml: i64) -> Option<i64> {
    (volume_ml > 0).then(|| ratio(cost_gr.into(), volume_ml.into(), 10_000))
}

/// Volume in ml from a paid amount and a unit price.
pub fn volume_from_cost(cost_gr: i64, price_milli: i64) -> Option<i64> {
    (price_milli > 0).then(|| ratio(cost_gr.into(), price_milli.into(), 10_000))
}

/// The largest whole number a double holds exactly; more is a typing mistake.
const MAX: i128 = (1 << 53) - 1;

/// Parses a user-typed decimal ("3,49", "3.49", "1 234,5") into an integer scaled by
/// 10^scale. Returns None for anything that is not a plain non-negative decimal.
/// Digits beyond `scale` are rounded half up.
pub fn parse_decimal(input: &str, scale: usize) -> Option<i64> {
    let plain: String = input.chars().filter(|c| !c.is_whitespace()).collect::<String>().replacen(',', ".", 1);
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    if whole.is_empty() && fraction.is_empty() || !(whole.bytes().chain(fraction.bytes())).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut digits: Vec<u8> = fraction.bytes().chain(std::iter::repeat(b'0')).take(scale + 1).collect();
    let round = digits.pop().is_some_and(|digit| digit >= b'5');
    let kept = String::from_utf8(digits).ok()?;
    let value = format!("0{whole}{kept}").parse::<i128>().ok()? + i128::from(round);
    (value <= MAX).then_some(value as i64)
}

/// Integer scaled by 10^scale -> plain "123.450" string (dot, no grouping). Used by CSV.
pub fn to_plain_decimal(value: i64, scale: usize) -> String {
    let digits = format!("{:0>width$}", value.abs(), width = scale + 1);
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let sign = if value < 0 { "-" } else { "" };
    if scale == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
}
