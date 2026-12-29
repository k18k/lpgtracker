//! Period analytics. Attribution rules (shown on screen as well):
//! - an LPG interval belongs to the period containing its closing full fill;
//! - a petrol purchase belongs to the period containing its purchase date;
//! - LPG cash spending counts each fill on its own date.
//!
//! Ranges are half-open [start, end) in local time.

use uxide::prelude::t;

use super::ledger::{Interval, Ledger, consumption_cl100, exact_per100_gr, per100_gr};
use super::money::{Exact, exact_from_gr, ratio, round_to_gr};
use super::time::{DAY, add_days, start_of_day, start_of_month, start_of_year};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Days7,
    Days30,
    Days90,
    Month,
    PreviousMonth,
    Year,
    All,
    Custom,
}

impl Preset {
    pub fn label(self) -> String {
        match self {
            Preset::Days7 => t!("period.days_7"),
            Preset::Days30 => t!("period.days_30"),
            Preset::Days90 => t!("period.days_90"),
            Preset::Month => t!("period.month"),
            Preset::PreviousMonth => t!("period.previous_month"),
            Preset::Year => t!("period.year"),
            Preset::All => t!("period.all"),
            Preset::Custom => t!("period.custom"),
        }
    }

    /// The days it stands for, inside a sentence.
    pub fn span(self) -> String {
        match self {
            Preset::Days7 => t!("period.last_7"),
            Preset::Days30 => t!("period.last_30"),
            Preset::Days90 => t!("period.last_90"),
            Preset::Month => t!("period.this_month"),
            Preset::PreviousMonth => t!("period.last_month"),
            Preset::Year => t!("period.this_year"),
            Preset::All => t!("period.all_time"),
            Preset::Custom => t!("period.own"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: i64,
    pub end: i64,
}

impl Range {
    pub fn contains(&self, at: i64) -> bool {
        at >= self.start && at < self.end
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedRange {
    /// None is the whole history.
    pub range: Option<Range>,
    pub previous: Option<Range>,
}

impl ResolvedRange {
    pub fn contains(&self, at: i64) -> bool {
        self.range.is_none_or(|range| range.contains(at))
    }
}

fn days_between(start: i64, end: i64) -> i64 {
    (end - start + DAY / 2).div_euclid(DAY)
}

/// `custom` holds the first and the last day, in any order.
pub fn resolve_range(preset: Preset, now: i64, custom: (i64, i64)) -> ResolvedRange {
    let tomorrow = add_days(start_of_day(now), 1);
    let some = |start: i64, end: i64, previous: (i64, i64)| ResolvedRange {
        range: Some(Range { start, end }),
        previous: Some(Range { start: previous.0, end: previous.1 }),
    };
    let last_days = |days: i64| {
        let start = add_days(tomorrow, -days);
        some(start, tomorrow, (add_days(start, -days), start))
    };
    // From `start` to today, compared with as many days from `before`.
    let to_date = |start: i64, before: i64| {
        let end = add_days(before, days_between(start, tomorrow)).min(start);
        some(start, tomorrow, (before, end))
    };
    match preset {
        Preset::Days7 => last_days(7),
        Preset::Days30 => last_days(30),
        Preset::Days90 => last_days(90),
        Preset::Month => to_date(start_of_month(now, 0), start_of_month(now, -1)),
        Preset::Year => to_date(start_of_year(now, 0), start_of_year(now, -1)),
        Preset::PreviousMonth => {
            let start = start_of_month(now, -1);
            some(start, start_of_month(now, 0), (start_of_month(now, -2), start))
        }
        Preset::Custom => {
            let start = start_of_day(custom.0.min(custom.1));
            let end = add_days(start_of_day(custom.0.max(custom.1)), 1);
            some(start, end, (add_days(start, -days_between(start, end)), start))
        }
        Preset::All => ResolvedRange { range: None, previous: None },
    }
}

#[derive(Debug, Clone, Default)]
pub struct PeriodStats {
    pub intervals: Vec<Interval>,
    pub distance_m: i64,
    pub gross_gr: i64,
    pub petrol_gr: i64,
    pub net_gr: i64,
    /// All LPG paid in the period (cash), including anchors and open fills.
    pub lpg_cash_gr: i64,
    pub petrol_count: usize,
    pub consumption_cl100: Option<i64>,
    pub min_consumption_cl100: Option<i64>,
    pub max_consumption_cl100: Option<i64>,
    /// (LPG counted + petrol) per 100 km.
    pub cost_per100_gr: Option<i64>,
    pub lpg_per100_gr: Option<i64>,
    pub hypo_per100_gr: Option<i64>,
    pub net_per_km_gr: Option<i64>,
    /// Petrol share of total fuel cash in the period, basis points.
    pub petrol_share_bp: Option<i64>,
    pub avg_lpg_price_milli: Option<i64>,
    pub avg_petrol_price_milli: Option<i64>,
    pub empty: bool,
}

pub fn period_stats(ledger: &Ledger, range: Option<Range>) -> PeriodStats {
    let inside = |at: i64| range.is_none_or(|range| range.contains(at));
    let intervals: Vec<Interval> = ledger.intervals.iter().filter(|i| inside(i.closing_at)).cloned().collect();
    let fills: Vec<_> = ledger.fills.iter().filter(|f| inside(f.at)).collect();
    let petrol: Vec<_> = ledger.petrol.iter().filter(|p| inside(p.at)).collect();

    let distance_m: i64 = intervals.iter().map(|i| i.distance_m).sum();
    let volume_ml: i64 = intervals.iter().map(|i| i.volume_ml).sum();
    let lpg_counted_gr: i64 = intervals.iter().map(|i| i.lpg_cost_gr).sum();
    let hypo: Exact = intervals.iter().map(|i| i.hypo_exact).sum();
    let gross = hypo - exact_from_gr(lpg_counted_gr);
    let petrol_gr: i64 = petrol.iter().map(|p| p.cost_gr).sum();
    let net = gross - exact_from_gr(petrol_gr);
    let lpg_cash_gr: i64 = fills.iter().map(|f| f.cost_gr).sum();
    let fill_volume: i64 = fills.iter().map(|f| f.volume_ml).sum();
    let (petrol_volume, petrol_priced) = petrol
        .iter()
        .filter_map(|p| p.volume_ml.filter(|ml| *ml > 0).map(|ml| (ml, p.cost_gr)))
        .fold((0, 0), |(volume, cost), (ml, gr)| (volume + ml, cost + gr));
    let consumption = || intervals.iter().map(|i| i.consumption_cl100);
    let cash = lpg_cash_gr + petrol_gr;
    let measured = distance_m > 0;

    PeriodStats {
        distance_m,
        gross_gr: round_to_gr(gross),
        petrol_gr,
        net_gr: round_to_gr(net),
        lpg_cash_gr,
        petrol_count: petrol.len(),
        consumption_cl100: measured.then(|| consumption_cl100(volume_ml, distance_m)),
        min_consumption_cl100: consumption().min(),
        max_consumption_cl100: consumption().max(),
        cost_per100_gr: measured.then(|| per100_gr(lpg_counted_gr + petrol_gr, distance_m)),
        lpg_per100_gr: measured.then(|| per100_gr(lpg_counted_gr, distance_m)),
        hypo_per100_gr: measured.then(|| exact_per100_gr(hypo, distance_m)),
        net_per_km_gr: measured.then(|| ratio(net, exact_from_gr(distance_m), 1000)),
        petrol_share_bp: (cash > 0).then(|| ratio(petrol_gr.into(), cash.into(), 10_000)),
        avg_lpg_price_milli: (fill_volume > 0).then(|| ratio(lpg_cash_gr.into(), fill_volume.into(), 10_000)),
        avg_petrol_price_milli: (petrol_volume > 0)
            .then(|| ratio(i128::from(petrol_priced), i128::from(petrol_volume), 10_000)),
        empty: intervals.is_empty() && fills.is_empty() && petrol.is_empty(),
        intervals,
    }
}

#[derive(Debug, Clone)]
pub struct MonthBucket {
    pub start: i64,
    pub stats: PeriodStats,
}

/// Calendar months from the first to the last event (or the given range), empty months included.
pub fn monthly_buckets(ledger: &Ledger, range: Option<Range>, now: i64) -> Vec<MonthBucket> {
    let times = || ledger.fills.iter().map(|f| f.at).chain(ledger.petrol.iter().map(|p| p.at));
    let (Some(earliest), Some(latest)) = (times().min(), times().max()) else { return Vec::new() };
    let (first, last) = match range {
        Some(range) => (range.start.max(earliest), (range.end - 1).min(now.max(latest))),
        None => (earliest, latest),
    };
    let mut buckets = Vec::new();
    let mut start = start_of_month(first, 0);
    while start <= last && buckets.len() <= 600 {
        let end = start_of_month(start, 1);
        buckets.push(MonthBucket { start, stats: period_stats(ledger, Some(Range { start, end })) });
        start = end;
    }
    buckets
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CumulativePoint {
    pub at: i64,
    pub net_gr: i64,
}

/// Net fuel savings over time: + gross saving at each interval close, − each petrol
/// purchase. Starts with a zero at the first entry.
pub fn cumulative_series(ledger: &Ledger) -> Vec<CumulativePoint> {
    let mut events: Vec<(i64, u8, Exact)> = ledger
        .intervals
        .iter()
        .map(|i| (i.closing_at, 0, i.gross_exact))
        .chain(ledger.petrol.iter().map(|p| (p.at, 1, -exact_from_gr(p.cost_gr))))
        .collect();
    events.sort_by_key(|(at, order, _)| (*at, *order));
    let Some((first, ..)) = events.first() else { return Vec::new() };
    let start = ledger.fills.first().map_or(*first, |fill| fill.at.min(*first));
    let mut sum = 0;
    let mut series = vec![CumulativePoint { at: start, net_gr: 0 }];
    for (at, _, change) in events {
        sum += change;
        series.push(CumulativePoint { at, net_gr: round_to_gr(sum) });
    }
    series
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Milestone {
    pub threshold_gr: i64,
    pub label: String,
    pub reached_at: Option<i64>,
}

pub fn milestones(series: &[CumulativePoint], install_cost_gr: i64) -> Vec<Milestone> {
    let mut marks = vec![(10_000, t!("mark.first")), (50_000, "500 zł".into()), (100_000, "1000 zł".into())];
    if install_cost_gr > 0 {
        marks.extend([
            (ratio(install_cost_gr.into(), 4, 1), t!("mark.quarter")),
            (ratio(install_cost_gr.into(), 2, 1), t!("mark.half")),
            (ratio(i128::from(install_cost_gr) * 3, 4, 1), t!("mark.three_quarters")),
            (install_cost_gr, t!("mark.paid_back")),
            (install_cost_gr * 2, t!("mark.second")),
        ]);
    }
    marks.sort_by_key(|(gr, _)| *gr);
    marks.dedup_by_key(|(gr, _)| *gr);
    marks
        .into_iter()
        .map(|(threshold_gr, label)| Milestone {
            threshold_gr,
            label,
            reached_at: series.iter().find(|p| p.net_gr >= threshold_gr).map(|p| p.at),
        })
        .collect()
}

/// The intervals that saved most and least per kilometre, of those long enough to tell.
pub fn best_and_worst(ledger: &Ledger) -> Option<(Interval, Interval)> {
    let long: Vec<&Interval> = ledger.intervals.iter().filter(|i| i.distance_m >= 50_000).collect();
    if long.len() < 2 {
        return None;
    }
    // a/b > c/d as a·d > c·b, without rounding.
    let better = |a: &&&Interval, b: &&&Interval| {
        (a.gross_exact * i128::from(b.distance_m)).cmp(&(b.gross_exact * i128::from(a.distance_m)))
    };
    let best = long.iter().rev().max_by(better)?;
    let worst = long.iter().rev().min_by(better)?;
    Some(((*best).clone(), (*worst).clone()))
}

/// Change from previous to current, basis points of |previous|; None when not comparable.
pub fn change_bp(current: i64, previous: Option<i64>) -> Option<i64> {
    let previous = previous.filter(|value| *value != 0)?;
    Some(ratio(i128::from(current - previous), i128::from(previous.abs()), 10_000))
}
