//! Payback forecast. Rates are net fuel savings per kilometre:
//! (hypothetical petrol − LPG paid − petrol bought) / measured distance.
//! Estimates are floats on purpose: they are never stored or summed.

use super::ledger::{Interval, Ledger, Totals};
use super::money::{Exact, NANO_PER_GR};
use super::time::DAY;
use super::types::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Confidence {
    #[default]
    None,
    Low,
    Medium,
    High,
}

/// Which intervals the forecast is made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Basis {
    #[default]
    All,
    Recent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rate {
    /// Grosze saved per km, net of petrol purchases.
    pub gr_per_km: f64,
    pub distance_km: f64,
    pub intervals: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scenario {
    pub gr_per_km: f64,
    /// None when the rate is zero or negative: payback is not reachable at this pace.
    pub remaining_km: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Forecast {
    pub paid_back: bool,
    pub confidence: Confidence,
    pub all: Option<Rate>,
    pub recent: Option<Rate>,
    /// What the headline estimate was made from.
    pub basis: Basis,
    pub base: Option<Scenario>,
    pub optimistic: Option<Scenario>,
    pub pessimistic: Option<Scenario>,
    /// Months to payback at the base rate and km/day, only with enough history.
    pub rough_months: Option<f64>,
    /// Projected extra net savings (grosze) after driving so many km at the base rate.
    pub projections: Vec<(i64, i64)>,
}

fn to_gr(exact: Exact) -> f64 {
    exact as f64 / NANO_PER_GR as f64
}

fn rate_of(intervals: &[Interval]) -> Option<Rate> {
    let distance_km = intervals.iter().map(|i| i.distance_m).sum::<i64>() as f64 / 1000.0;
    if distance_km <= 0.0 {
        return None;
    }
    let gross = to_gr(intervals.iter().map(|i| i.gross_exact).sum());
    let petrol = intervals.iter().map(|i| i.petrol_gr).sum::<i64>() as f64;
    Some(Rate { gr_per_km: (gross - petrol) / distance_km, distance_km, intervals: intervals.len() })
}

fn scenario(remaining_gr: i64, gr_per_km: f64) -> Scenario {
    let remaining_km =
        if remaining_gr <= 0 { Some(0.0) } else { (gr_per_km > 0.0).then_some(remaining_gr as f64 / gr_per_km) };
    Scenario { gr_per_km, remaining_km }
}

/// Distance-weighted quantile of per-interval net rates.
fn weighted_quantile(items: &[(f64, f64)], q: f64) -> f64 {
    let mut sorted = items.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = sorted.iter().map(|(_, weight)| weight).sum();
    let mut passed = 0.0;
    for (value, weight) in &sorted {
        passed += weight;
        if passed >= total * q {
            return *value;
        }
    }
    sorted.last().map_or(0.0, |(value, _)| *value)
}

pub fn confidence_of(intervals: usize, distance_km: f64) -> Confidence {
    match intervals {
        0 => Confidence::None,
        n if n < 3 || distance_km < 1500.0 => Confidence::Low,
        n if n < 8 || distance_km < 5000.0 => Confidence::Medium,
        _ => Confidence::High,
    }
}

pub fn build_forecast(ledger: &Ledger, totals: &Totals, settings: &Settings, basis: Basis) -> Forecast {
    let intervals = &ledger.intervals;
    let distance_km = totals.measured_distance_m as f64 / 1000.0;

    // Whole history: every petrol purchase counts, also those outside measured intervals.
    let all = (distance_km > 0.0).then(|| Rate {
        gr_per_km: to_gr(totals.net_exact) / distance_km,
        distance_km,
        intervals: intervals.len(),
    });
    let window = settings.recent_window.max(1) as usize;
    let last = &intervals[intervals.len().saturating_sub(window)..];
    let recent = if intervals.len() > window { rate_of(last) } else { None };

    let (basis, chosen, pool) = match (basis, recent) {
        (Basis::Recent, Some(recent)) => (Basis::Recent, Some(recent), last),
        _ => (Basis::All, all, intervals.as_slice()),
    };
    let mut forecast = Forecast {
        paid_back: totals.net_gr >= totals.install_cost_gr && totals.install_cost_gr > 0,
        all,
        recent,
        basis,
        ..Default::default()
    };
    let Some(chosen) = chosen else { return forecast };

    forecast.confidence = confidence_of(chosen.intervals, chosen.distance_km);
    let base = scenario(totals.remaining_gr, chosen.gr_per_km);
    forecast.base = Some(base);
    if pool.len() >= 3 {
        let items: Vec<(f64, f64)> = pool
            .iter()
            .map(|i| {
                let km = i.distance_m as f64 / 1000.0;
                ((to_gr(i.gross_exact) - i.petrol_gr as f64) / km, km)
            })
            .collect();
        let better = chosen.gr_per_km.max(weighted_quantile(&items, 0.75));
        let worse = chosen.gr_per_km.min(weighted_quantile(&items, 0.25));
        forecast.optimistic = Some(scenario(totals.remaining_gr, better));
        forecast.pessimistic = Some(scenario(totals.remaining_gr, worse));
    }
    if let (Some(first), Some(last)) = (intervals.first(), intervals.last()) {
        let days = (last.closing_at - first.start_at) as f64 / DAY as f64;
        if days >= 30.0 && forecast.confidence != Confidence::Low {
            let km_per_day = distance_km / days;
            forecast.rough_months = base.remaining_km.map(|km| km / km_per_day / 30.44);
        }
    }
    forecast.projections = [1000, 5000, 10_000].map(|km| (km, (km as f64 * chosen.gr_per_km).round() as i64)).to_vec();
    forecast
}

#[derive(Debug, Clone, Copy)]
pub struct SimulationInput {
    pub lpg_price_milli: i64,
    pub petrol_price_milli: i64,
    /// Measured LPG consumption, hundredths of l/100 km.
    pub lpg_consumption_cl100: i64,
    pub ref_consumption_ml100: i64,
    /// Petrol bought per 100 km, grosze.
    pub petrol_per100_gr: f64,
    pub remaining_gr: i64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationResult {
    pub lpg_per100_gr: f64,
    pub petrol_only_per100_gr: f64,
    pub net_per100_gr: f64,
    pub remaining_km: Option<f64>,
}

/// What-if model at given prices, using the owner's measured consumption and petrol habit.
pub fn simulate(i: SimulationInput) -> SimulationResult {
    let lpg_per100_gr = i.lpg_consumption_cl100 as f64 / 100.0 * (i.lpg_price_milli as f64 / 10.0);
    let petrol_only_per100_gr = i.ref_consumption_ml100 as f64 / 1000.0 * (i.petrol_price_milli as f64 / 10.0);
    let net_per100_gr = petrol_only_per100_gr - lpg_per100_gr - i.petrol_per100_gr;
    let remaining_km = scenario(i.remaining_gr, net_per100_gr / 100.0).remaining_km;
    SimulationResult { lpg_per100_gr, petrol_only_per100_gr, net_per100_gr, remaining_km }
}
