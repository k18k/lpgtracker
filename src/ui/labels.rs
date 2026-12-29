//! Words for what the domain only names.

use crate::domain::forecast::Confidence;
use crate::domain::format::{fmt_scaled, plural};
use crate::domain::ledger::{DiscardReason, FillRole};

pub fn confidence(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::None => "brak danych",
        Confidence::Low => "mało danych",
        Confidence::Medium => "umiarkowana pewność",
        Confidence::High => "stabilne dane",
    }
}

pub fn role(role: FillRole) -> &'static str {
    match role {
        FillRole::Anchor => "Start pomiaru",
        FillRole::Closing => "Pełne, zamyka pomiar",
        FillRole::Partial => "Częściowe",
        FillRole::Open => "W toku",
        FillRole::Discarded => "Poza pomiarem",
        FillRole::Unanchored => "Przed pierwszym pełnym",
    }
}

pub fn explain_role(role: FillRole) -> &'static str {
    match role {
        FillRole::Anchor => {
            "Od tego pełnego baku liczy się następny pomiar. Paliwo z tego tankowania zostaje w zbiorniku, więc jego koszt nie wchodzi do bilansu oszczędności."
        }
        FillRole::Closing => {
            "Pełne tankowanie zamyka pomiar od poprzedniego pełnego baku. Ilość LPG z tego (i ewentualnych częściowych) tankowań to dokładnie to, co samochód spalił na tym dystansie."
        }
        FillRole::Partial => {
            "Tankowanie niepełne. Jego litry, koszt i dystans doliczają się do najbliższego pełnego tankowania."
        }
        FillRole::Open => "Pomiar jeszcze trwa. Wynik pojawi się przy następnym pełnym tankowaniu.",
        FillRole::Discarded => {
            "Ten odcinek nie jest liczony, bo nie da się go wiarygodnie zmierzyć. Kolejne pełne tankowanie rozpoczyna nowy pomiar."
        }
        FillRole::Unanchored => "Przed pierwszym pełnym bakiem nie ma od czego liczyć spalania.",
    }
}

pub fn discard_reason(reason: DiscardReason) -> &'static str {
    match reason {
        DiscardReason::Restart => "pomiar zaczęty od nowa",
        DiscardReason::MissingDistance => "brak dystansu w jednym z tankowań",
        DiscardReason::NoDistance => "zerowy dystans",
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
        return "około miesiąca".into();
    }
    if months < 18.0 {
        let months = months.round() as usize;
        return format!("około {months} {}", plural(months, "miesiąca", "miesięcy", "miesięcy"));
    }
    let halves = (months / 6.0).round() as i64;
    let years = fmt_scaled(halves * 5, 1, if halves % 2 == 0 { 0 } else { 1 });
    format!("około {years} lat")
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
        assert_eq!(km_estimate(None), "—");
        assert_eq!(km_estimate(Some(847.0)), "~850");
        assert_eq!(km_estimate(Some(23_456.0)), "~23\u{a0}500");
        assert_eq!(months_estimate(1.2), "około miesiąca");
        assert_eq!(months_estimate(4.4), "około 4 miesięcy");
        assert_eq!(months_estimate(30.0), "około 2,5 lat");
        assert_eq!(months_estimate(24.0), "około 2 lat");
    }
}
