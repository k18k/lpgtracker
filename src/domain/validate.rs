//! What the forms check before saving: errors stop it, warnings only say so.

use std::hash::BuildHasher;

use super::ledger::consumption_cl100;
use super::time::{MINUTE, now};
use super::types::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    At,
    Trip,
    Volume,
    Cost,
    Price,
    PetrolPrice,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub field: Field,
    pub message: String,
    pub error: bool,
}

fn error(field: Field, message: &str) -> Issue {
    Issue { field, message: message.into(), error: true }
}

fn warning(field: Field, message: &str) -> Issue {
    Issue { field, message: message.into(), error: false }
}

const ODD_PETROL_PRICE: &str = "Nietypowa cena benzyny. Sprawdź przecinek.";
const IN_FUTURE: &str = "Data jest w przyszłości.";

fn missing(value: Option<i64>) -> bool {
    value.is_none_or(|value| value <= 0)
}

/// Whether a price was given and is not one a station would have.
fn odd_price(price: Option<i64>, usual: std::ops::RangeInclusive<i64>) -> bool {
    price.is_some_and(|price| price > 0 && !usual.contains(&price))
}

#[derive(Debug, Clone, PartialEq)]
pub struct LpgDraft {
    pub at: i64,
    pub trip_m: Option<i64>,
    pub volume_ml: Option<i64>,
    pub cost_gr: Option<i64>,
    pub price_milli: Option<i64>,
    pub petrol_price_milli: Option<i64>,
    pub full: bool,
    pub restart: bool,
    /// True when this will be the first LPG entry (it only starts measurement).
    pub is_first: bool,
}

pub fn validate_lpg(d: &LpgDraft, settings: &Settings) -> Vec<Issue> {
    let mut issues = Vec::new();
    let measures = !d.is_first && !d.restart;
    if missing(d.volume_ml) {
        issues.push(error(Field::Volume, "Podaj liczbę zatankowanych litrów LPG."));
    }
    if missing(d.cost_gr) {
        issues.push(error(Field::Cost, "Podaj cenę za litr albo kwotę tankowania."));
    }
    if missing(d.petrol_price_milli) {
        issues.push(error(Field::PetrolPrice, "Podaj aktualną cenę benzyny, bez niej nie policzę oszczędności."));
    }
    if measures && missing(d.trip_m) {
        let message = "Podaj dystans z licznika podróży albo zaznacz, że pomiar zaczyna się od nowa.";
        issues.push(error(Field::Trip, message));
    }
    if d.at > now() + 5 * MINUTE {
        issues.push(warning(Field::At, IN_FUTURE));
    }
    if odd_price(d.price_milli, 1500..=6000) {
        issues.push(warning(Field::Price, "Nietypowa cena LPG. Sprawdź przecinek."));
    }
    if odd_price(d.petrol_price_milli, 3500..=12_000) {
        issues.push(warning(Field::PetrolPrice, ODD_PETROL_PRICE));
    }
    if let (Some(volume), Some(capacity)) = (d.volume_ml, settings.tank_capacity_ml.filter(|ml| *ml > 0)) {
        let usable = capacity * settings.tank_fill_pct / 100;
        if volume * 100 > usable * 108 {
            let message = format!(
                "To więcej, niż mieści zbiornik (ok. {} l przy {}%).",
                (usable + 500) / 1000,
                settings.tank_fill_pct
            );
            issues.push(warning(Field::Volume, &message));
        }
    }
    if let (Some(trip), Some(volume)) = (d.trip_m, d.volume_ml)
        && d.full
        && measures
        && volume > 0
        && trip >= 20_000
    {
        match consumption_cl100(volume, trip) {
            ..400 => issues
                .push(warning(Field::Trip, "Wychodzi bardzo niskie spalanie. Czy poprzednie tankowanie było wpisane?")),
            2501.. => {
                issues.push(warning(Field::Trip, "Wychodzi bardzo wysokie spalanie. Sprawdź dystans."));
            }
            _ => {}
        }
    }
    issues
}

pub fn validate_petrol(at: i64, cost_gr: Option<i64>, price_milli: Option<i64>) -> Vec<Issue> {
    let mut issues = Vec::new();
    if missing(cost_gr) {
        issues.push(error(Field::Cost, "Podaj kwotę zakupu."));
    }
    if at > now() + 5 * MINUTE {
        issues.push(warning(Field::At, IN_FUTURE));
    }
    if odd_price(price_milli, 3500..=12_000) {
        issues.push(warning(Field::Price, ODD_PETROL_PRICE));
    }
    issues
}

/// A new id, such as `lpg_mb1x2y3z0a9b8c7d6e`: the time and something random, so
/// that entries from two phones never clash.
pub fn new_id(prefix: &str) -> String {
    fn base36(mut number: u64) -> String {
        let mut digits = Vec::new();
        while number > 0 {
            digits.push(char::from_digit((number % 36) as u32, 36).unwrap_or('0'));
            number /= 36;
        }
        digits.iter().rev().collect()
    }
    // Every `RandomState` has keys of its own.
    let random = std::hash::RandomState::new().hash_one(now()) % 36_u64.pow(10);
    format!("{prefix}_{}{:0>10}", base36(now() as u64), base36(random))
}
