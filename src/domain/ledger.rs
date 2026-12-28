//! Full-to-full LPG accounting.
//!
//! Entries are ordered chronologically. The first full fill (or the first full fill
//! after a restart) is an *anchor*: it starts measurement and is not an interval.
//! Every later entry adds its trip distance, volume and cost to the open interval;
//! the next full fill closes it. A closed interval is trusted only when every entry
//! in it has a known trip distance and the closing fill is not marked as a restart.
//! Untrusted intervals are discarded rather than guessed.

use std::collections::HashMap;

use super::money::{Exact, exact_from_gr, hypothetical_petrol, ratio, round_to_gr};
use super::types::{Dataset, LpgFill, PetrolPurchase, Settings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillRole {
    /// Starts measurement, its fuel sits in the tank.
    Anchor,
    /// Full fill that closes a trusted interval.
    Closing,
    /// Partial fill inside a trusted interval.
    Partial,
    /// After the last full fill, interval not closed yet.
    Open,
    /// Part of an untrusted interval.
    Discarded,
    /// Partial fill before any full fill.
    Unanchored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscardReason {
    Restart,
    MissingDistance,
    NoDistance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    /// Id of the full fill that closes the interval; it is also the interval id.
    pub id: String,
    pub closing_at: i64,
    pub start_at: i64,
    pub fill_ids: Vec<String>,
    pub distance_m: i64,
    pub volume_ml: i64,
    pub lpg_cost_gr: i64,
    pub hypo_exact: Exact,
    pub hypo_gr: i64,
    /// Saving before deducting petrol purchases.
    pub gross_exact: Exact,
    pub gross_gr: i64,
    /// Petrol bought in (start_at, closing_at].
    pub petrol_gr: i64,
    /// Weighted petrol price over the interval's segments, milli-zł/l.
    pub petrol_price_milli: i64,
    /// Hundredths of l/100 km.
    pub consumption_cl100: i64,
    /// Grosze per 100 km.
    pub lpg_cost_per100_gr: i64,
    pub hypo_per100_gr: i64,
    /// Basis points: (hypo - lpg) / hypo.
    pub saving_pct_bp: i64,
}

impl Interval {
    /// Saving in grosze per 100 km, before petrol purchases.
    pub fn gross_per100_gr(&self) -> i64 {
        ratio(self.gross_gr.into(), self.distance_m.into(), 100_000)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiscardedInterval {
    pub closing_id: String,
    pub fill_ids: Vec<String>,
    pub reason: DiscardReason,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FillInfo {
    pub role: FillRole,
    /// Interval this fill belongs to (closing or partial).
    pub interval_id: Option<String>,
    /// The number of the fill in chronological order, from 1.
    pub serial: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {
    pub fills: Vec<LpgFill>,
    pub petrol: Vec<PetrolPurchase>,
    /// Trusted closed intervals, chronological.
    pub intervals: Vec<Interval>,
    pub discarded: Vec<DiscardedInterval>,
    pub fill_info: HashMap<String, FillInfo>,
}

impl Ledger {
    pub fn fill(&self, id: &str) -> Option<&LpgFill> {
        self.fills.iter().find(|fill| fill.id == id)
    }

    pub fn interval(&self, id: &str) -> Option<&Interval> {
        self.intervals.iter().find(|interval| interval.id == id)
    }

    pub fn serial(&self, id: &str) -> usize {
        self.fill_info.get(id).map_or(0, |info| info.serial)
    }
}

pub fn consumption_cl100(volume_ml: i64, distance_m: i64) -> i64 {
    ratio(volume_ml.into(), distance_m.into(), 10_000)
}

/// Grosze per 100 km.
pub fn per100_gr(cost_gr: i64, distance_m: i64) -> i64 {
    ratio(cost_gr.into(), distance_m.into(), 100_000)
}

/// Grosze per 100 km from an exact amount.
pub fn exact_per100_gr(amount: Exact, distance_m: i64) -> i64 {
    ratio(amount, exact_from_gr(distance_m), 100_000)
}

pub fn build_ledger(data: &Dataset) -> Ledger {
    let mut fills = data.fills.clone();
    fills.sort_by(|a, b| (a.at, a.created_at, &a.id).cmp(&(b.at, b.created_at, &b.id)));
    let mut petrol = data.petrol.clone();
    petrol.sort_by(|a, b| (a.at, a.created_at, &a.id).cmp(&(b.at, b.created_at, &b.id)));

    let mut fill_info: HashMap<String, FillInfo> = fills
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.clone(), FillInfo { role: FillRole::Unanchored, interval_id: None, serial: i + 1 }))
        .collect();
    let mut set_role = |fill: &LpgFill, role: FillRole, interval: Option<&str>| {
        if let Some(info) = fill_info.get_mut(&fill.id) {
            info.role = role;
            info.interval_id = interval.map(str::to_string);
        }
    };
    let ids = |members: &[&LpgFill]| members.iter().map(|m| m.id.clone()).collect::<Vec<_>>();

    let mut intervals = Vec::new();
    let mut discarded = Vec::new();
    // When the last trusted full tank was; None while there is none.
    let mut anchor: Option<i64> = None;
    let mut pending: Vec<&LpgFill> = Vec::new();

    for f in &fills {
        let Some(start_at) = anchor else {
            if f.full {
                anchor = Some(f.at);
                set_role(f, FillRole::Anchor, None);
            }
            continue;
        };
        pending.push(f);
        if f.restart && !f.full {
            // Measurement broken by a partial fill: drop what we have and wait for a full fill.
            let members = std::mem::take(&mut pending);
            members.iter().for_each(|m| set_role(m, FillRole::Discarded, None));
            discarded.push(DiscardedInterval {
                closing_id: f.id.clone(),
                fill_ids: ids(&members),
                reason: DiscardReason::Restart,
            });
            anchor = None;
            continue;
        }
        if !f.full {
            continue;
        }

        let members = std::mem::take(&mut pending);
        anchor = Some(f.at);
        let reason = if f.restart {
            Some(DiscardReason::Restart)
        } else if members.iter().any(|m| m.trip_m.is_none()) {
            Some(DiscardReason::MissingDistance)
        } else if members.iter().filter_map(|m| m.trip_m).sum::<i64>() <= 0 {
            Some(DiscardReason::NoDistance)
        } else {
            None
        };
        if let Some(reason) = reason {
            members.iter().for_each(|m| set_role(m, FillRole::Discarded, None));
            discarded.push(DiscardedInterval { closing_id: f.id.clone(), fill_ids: ids(&members), reason });
            // A discarded full fill still leaves a full tank: it anchors the next interval.
            set_role(f, FillRole::Anchor, None);
            continue;
        }

        for m in &members {
            set_role(m, if m.id == f.id { FillRole::Closing } else { FillRole::Partial }, Some(&f.id));
        }
        intervals.push(make_interval(start_at, f, &members, &data.settings, &petrol));
    }
    pending.iter().for_each(|m| set_role(m, FillRole::Open, None));

    Ledger { fills, petrol, intervals, discarded, fill_info }
}

fn make_interval(
    start_at: i64,
    closing: &LpgFill,
    members: &[&LpgFill],
    settings: &Settings,
    petrol: &[PetrolPurchase],
) -> Interval {
    let trip = |m: &LpgFill| m.trip_m.unwrap_or(0);
    let distance_m: i64 = members.iter().map(|m| trip(m)).sum();
    let volume_ml: i64 = members.iter().map(|m| m.volume_ml).sum();
    let lpg_cost_gr: i64 = members.iter().map(|m| m.cost_gr).sum();
    let hypo_exact: Exact = members
        .iter()
        .map(|m| hypothetical_petrol(trip(m), settings.ref_consumption_ml100, m.petrol_price_milli))
        .sum();
    let weighted_price: i128 = members.iter().map(|m| i128::from(trip(m)) * i128::from(m.petrol_price_milli)).sum();
    let gross_exact = hypo_exact - exact_from_gr(lpg_cost_gr);
    Interval {
        id: closing.id.clone(),
        closing_at: closing.at,
        start_at,
        fill_ids: members.iter().map(|m| m.id.clone()).collect(),
        distance_m,
        volume_ml,
        lpg_cost_gr,
        hypo_exact,
        hypo_gr: round_to_gr(hypo_exact),
        gross_exact,
        gross_gr: round_to_gr(gross_exact),
        petrol_gr: petrol.iter().filter(|p| p.at > start_at && p.at <= closing.at).map(|p| p.cost_gr).sum(),
        petrol_price_milli: ratio(weighted_price, distance_m.into(), 1),
        consumption_cl100: consumption_cl100(volume_ml, distance_m),
        lpg_cost_per100_gr: per100_gr(lpg_cost_gr, distance_m),
        hypo_per100_gr: exact_per100_gr(hypo_exact, distance_m),
        saving_pct_bp: ratio(gross_exact, hypo_exact, 10_000),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Totals {
    pub measured_distance_m: i64,
    /// LPG cost of fills inside trusted intervals (the cost that buys the measured distance).
    pub lpg_counted_gr: i64,
    /// Every LPG złoty ever paid, including anchors, open and discarded fills.
    pub lpg_cash_gr: i64,
    pub petrol_gr: i64,
    pub hypo_exact: Exact,
    pub hypo_gr: i64,
    pub gross_gr: i64,
    /// Fuel saving after petrol purchases: hypo - LPG (counted) - petrol.
    pub net_exact: Exact,
    pub net_gr: i64,
    pub install_cost_gr: i64,
    pub remaining_gr: i64,
    /// Net - install cost; negative while not paid back.
    pub balance_gr: i64,
    /// Basis points, not clamped (can be negative or > 10000).
    pub progress_bp: i64,
    pub consumption_cl100: Option<i64>,
    pub net_per100_gr: Option<i64>,
    pub interval_count: usize,
}

pub fn compute_totals(ledger: &Ledger, settings: &Settings) -> Totals {
    let distance: i64 = ledger.intervals.iter().map(|i| i.distance_m).sum();
    let volume: i64 = ledger.intervals.iter().map(|i| i.volume_ml).sum();
    let lpg_counted_gr: i64 = ledger.intervals.iter().map(|i| i.lpg_cost_gr).sum();
    let hypo_exact: Exact = ledger.intervals.iter().map(|i| i.hypo_exact).sum();
    let petrol_gr: i64 = ledger.petrol.iter().map(|p| p.cost_gr).sum();
    let gross_exact = hypo_exact - exact_from_gr(lpg_counted_gr);
    let net_exact = gross_exact - exact_from_gr(petrol_gr);
    let net_gr = round_to_gr(net_exact);
    let install = settings.install_cost_gr;
    Totals {
        measured_distance_m: distance,
        lpg_counted_gr,
        lpg_cash_gr: ledger.fills.iter().map(|f| f.cost_gr).sum(),
        petrol_gr,
        hypo_exact,
        hypo_gr: round_to_gr(hypo_exact),
        gross_gr: round_to_gr(gross_exact),
        net_exact,
        net_gr,
        install_cost_gr: install,
        remaining_gr: (install - net_gr).max(0),
        balance_gr: net_gr - install,
        progress_bp: if install > 0 { ratio(net_exact, exact_from_gr(install), 10_000) } else { 0 },
        consumption_cl100: (distance > 0).then(|| consumption_cl100(volume, distance)),
        net_per100_gr: (distance > 0).then(|| exact_per100_gr(net_exact, distance)),
        interval_count: ledger.intervals.len(),
    }
}

/// How an interval compares with the one before and with all the others.
#[derive(Debug, Clone, Default)]
pub struct IntervalComparison {
    pub previous: Option<Interval>,
    /// Distance-weighted averages over all trusted intervals except this one.
    pub others_consumption_cl100: Option<i64>,
    pub others_lpg_per100_gr: Option<i64>,
    pub others_gross_per100_gr: Option<i64>,
}

pub fn compare_interval(ledger: &Ledger, interval_id: &str) -> IntervalComparison {
    let index = ledger.intervals.iter().position(|i| i.id == interval_id);
    let previous = index.and_then(|i| i.checked_sub(1)).map(|i| ledger.intervals[i].clone());
    let others: Vec<&Interval> = ledger.intervals.iter().filter(|i| i.id != interval_id).collect();
    let d: i64 = others.iter().map(|i| i.distance_m).sum();
    if d <= 0 {
        return IntervalComparison { previous, ..Default::default() };
    }
    IntervalComparison {
        previous,
        others_consumption_cl100: Some(consumption_cl100(others.iter().map(|i| i.volume_ml).sum(), d)),
        others_lpg_per100_gr: Some(per100_gr(others.iter().map(|i| i.lpg_cost_gr).sum(), d)),
        others_gross_per100_gr: Some(exact_per100_gr(others.iter().map(|i| i.gross_exact).sum(), d)),
    }
}
