//! Words for what the domain only names.

use uxide::prelude::t;

use crate::domain::forecast::Confidence;
use crate::domain::format::fmt_scaled;
use crate::domain::ledger::{DiscardReason, FillRole};

pub fn confidence(confidence: Confidence) -> String {
    match confidence {
        Confidence::None => t!("common.no_data"),
        Confidence::Low => t!("confidence.low"),
        Confidence::Medium => t!("confidence.medium"),
        Confidence::High => t!("confidence.high"),
    }
}

pub fn role(role: FillRole) -> String {
    match role {
        FillRole::Anchor => t!("role.anchor"),
        FillRole::Closing => t!("role.closing"),
        FillRole::Partial => t!("role.partial"),
        FillRole::Open => t!("role.open"),
        FillRole::Discarded => t!("role.discarded"),
        FillRole::Unanchored => t!("role.unanchored"),
    }
}

pub fn explain_role(role: FillRole) -> String {
    match role {
        FillRole::Anchor => {
            t!("role.anchor_about")
        }
        FillRole::Closing => {
            t!("role.closing_about")
        }
        FillRole::Partial => {
            t!("role.partial_about")
        }
        FillRole::Open => t!("role.open_about"),
        FillRole::Discarded => {
            t!("role.discarded_about")
        }
        FillRole::Unanchored => t!("role.unanchored_about"),
    }
}

pub fn discard_reason(reason: DiscardReason) -> String {
    match reason {
        DiscardReason::Restart => t!("role.restart"),
        DiscardReason::MissingDistance => t!("role.missing_distance"),
        DiscardReason::NoDistance => t!("role.no_distance"),
    }
}

/// An estimated distance, without digits it cannot know.
pub fn km_estimate(km: Option<f64>) -> String {
    let Some(km) = km else { return "—".into() };
    let step = if km < 1000.0 { 10.0 } else { 100.0 };
    format!("~{}", fmt_scaled(((km / step).round() * step) as i64, 0, 0))
}

pub fn km_distance(km: Option<f64>) -> String {
    if km.is_some() { format!("{} km", km_estimate(km)) } else { km_estimate(km) }
}

pub fn months_estimate(months: f64) -> String {
    if months < 1.5 {
        return t!("payback.month");
    }
    if months < 18.0 {
        let months = months.round() as usize;
        return t!("payback.months", count: months);
    }
    let halves = (months / 6.0).round() as i64;
    let years = fmt_scaled(halves * 5, 1, if halves % 2 == 0 { 0 } else { 1 });
    t!("payback.years", years: years)
}

pub fn lpg_serial(number: usize) -> String {
    format!("LPG {number:04}")
}

pub fn petrol_serial(number: usize) -> String {
    format!("PB {number:04}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_say_only_as_much_as_they_know() {
        let _phone = uxide::headless::Headless::mount_in("pl-PL", || "");
        assert_eq!(km_estimate(None), "—");
        assert_eq!(km_estimate(Some(847.0)), "~850");
        assert_eq!(km_estimate(Some(23_456.0)), "~23\u{a0}500");
        assert_eq!(months_estimate(1.2), "około miesiąca");
        assert_eq!(months_estimate(4.4), "około 4 miesięcy");
        assert_eq!(months_estimate(30.0), "około 2,5 lat");
        assert_eq!(months_estimate(24.0), "około 2 lat");
    }
}
