use std::cell::Cell;
use std::collections::HashSet;

use uxide::headless::Headless;

use super::csv::*;
use super::forecast::*;
use super::format::*;
use super::ledger::*;
use super::money::*;
use super::periods::*;
use super::time::*;
use super::types::*;
use super::validate::*;

/// A local date and time.
fn at(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> i64 {
    moment(jiff::civil::date(year, month, day).at(hour, minute, 0, 0))
}

thread_local!(static SERIAL: Cell<i64> = const { Cell::new(0) });

fn t0() -> i64 {
    at(2026, 1, 10, 12, 0)
}

fn day(n: i64) -> i64 {
    t0() + n * DAY
}

/// The owner's usual fill: 450 km, 40 l at 3,50, petrol 6,69.
fn fill(id: &str, on: i64) -> LpgFill {
    LpgFill {
        id: id.into(),
        at: day(on),
        trip_m: Some(450_000),
        volume_ml: 40_000,
        cost_gr: 14_000,
        price_milli: 3500,
        petrol_price_milli: 6690,
        full: true,
        restart: false,
        odometer_km: None,
        note: String::new(),
        created_at: day(on),
        updated_at: day(on),
    }
}

/// The first fill, which only starts measurement.
fn start() -> LpgFill {
    LpgFill { trip_m: None, ..fill("start", 0) }
}

fn petrol(on: i64, cost_gr: i64) -> PetrolPurchase {
    let serial = SERIAL.get() + 1;
    SERIAL.set(serial);
    PetrolPurchase {
        id: format!("p{serial}"),
        at: day(on),
        cost_gr,
        volume_ml: None,
        price_milli: None,
        note: String::new(),
        created_at: day(on),
        updated_at: day(on),
    }
}

/// The settings of a made-up car, for numbers checked by hand.
fn car() -> Settings {
    Settings {
        car_name: "Rodzinne kombi".into(),
        install_cost_gr: 360_000,
        ref_consumption_ml100: 7500,
        tank_capacity_ml: Some(80_000),
        onboarded: true,
        ..Default::default()
    }
}

fn dataset(fills: Vec<LpgFill>, petrol: Vec<PetrolPurchase>) -> Dataset {
    Dataset { settings: car(), fills, petrol }
}

fn totals(data: &Dataset) -> Totals {
    compute_totals(&build_ledger(data), &data.settings)
}

fn interval_ids(ledger: &Ledger) -> Vec<&str> {
    ledger.intervals.iter().map(|i| i.id.as_str()).collect()
}

fn role(ledger: &Ledger, id: &str) -> FillRole {
    ledger.fill_info[id].role
}

/// Texts and numbers are in the language of this phone while it is there.
fn phone(language: &str) -> Headless {
    uxide::set_languages(&["en", "pl"]);
    Headless::mount_in(language, || "")
}

/// Readable in assertions: normal spaces and a normal minus.
fn plain(text: String) -> String {
    text.replace(NBSP, " ").replace('−', "-")
}

mod money_and_format {
    use super::*;

    #[test]
    fn decimals_are_parsed_as_typed() {
        for (input, scale, value) in [
            ("3,49", 3, 3490),
            ("3.49", 3, 3490),
            ("3,4999", 3, 3500),
            ("1 234,5", 2, 123_450),
            ("1\u{a0}234,5", 2, 123_450),
            (",5", 2, 50),
            ("12", 3, 12_000),
            ("0", 2, 0),
        ] {
            assert_eq!(parse_decimal(input, scale), Some(value), "{input}");
        }
        for input in ["", ".", "abc", "1,2,3", "-5", "1e3", "3,4.5", "99999999999999999999"] {
            assert_eq!(parse_decimal(input, 2), None, "{input}");
        }
    }

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!([div_round(5, 2), div_round(-5, 2), div_round(4, 3)], [3, -3, 1]);
    }

    #[test]
    fn computes_pump_amounts_and_unit_prices() {
        assert_eq!(cost_from_price(40_000, 3500), 14_000);
        assert_eq!(cost_from_price(41_230, 3490), 14_389); // 143.8927 -> 143.89
        assert_eq!(price_from_cost(14_000, 40_000), Some(3500));
        assert_eq!(price_from_cost(10_000, 0), None);
        assert_eq!(volume_from_cost(3000, 6690), Some(4484));
    }

    #[test]
    fn writes_plain_decimals() {
        assert_eq!(to_plain_decimal(14_000, 2), "140.00");
        assert_eq!(to_plain_decimal(5, 3), "0.005");
        assert_eq!(to_plain_decimal(-1234, 2), "-12.34");
        assert_eq!(to_plain_decimal(123_456, 0), "123456");
    }

    #[test]
    fn formats_money_with_a_comma_and_groups_from_five_digits() {
        let _phone = phone("pl-PL");
        assert_eq!(plain(zl(14_000)), "140,00 zł");
        assert_eq!(plain(zl(123_456)), "1234,56 zł");
        assert_eq!(plain(zl(1_234_567)), "12 345,67 zł");
        assert_eq!(plain(zl(123_456_789)), "1 234 567,89 zł");
        assert_eq!(plain(zl(-5579)), "-55,79 zł");
        assert_eq!(plain(zl_signed(5579)), "+55,79 zł");
        assert_eq!(plain(zl_signed(0)), "0,00 zł");
        assert_eq!(plain(zl_round(360_050)), "3601 zł");
    }

    #[test]
    fn formats_units() {
        let _phone = phone("pl-PL");
        assert_eq!(plain(fmt_price(3490)), "3,49 zł/l");
        assert_eq!(plain(fmt_litres(40_230)), "40,23 l");
        assert_eq!(plain(fmt_km(450_000, 0)), "450 km");
        assert_eq!(plain(fmt_km(12_345_600, 1)), "12 345,6 km");
        assert_eq!(plain(fmt_consumption(889)), "8,89 l/100 km");
        assert_eq!(fmt_scaled(5, 3, 2), "0,01");
        assert_eq!(fmt_scaled(3, 0, 2), "3,00");
    }

    #[test]
    fn prepares_input_strings() {
        let _phone = phone("pl-PL");
        assert_eq!(to_input(Some(3490), 3, 0), "3,49");
        assert_eq!(to_input(Some(3000), 3, 2), "3,00");
        assert_eq!(to_input(Some(7500), 3, 0), "7,5");
        assert_eq!(to_input(Some(360_000), 2, 0), "3600");
        assert_eq!(to_input(None, 3, 0), "");
    }

    #[test]
    fn numbers_and_dates_follow_the_language() {
        let _phone = phone("en-GB");
        assert_eq!(plain(zl(123_456)), "1234.56 zł");
        assert_eq!(plain(zl(-123_456_789)), "-1,234,567.89 zł");
        assert_eq!(to_input(Some(3490), 3, 0), "3.49");
        let at = at(2026, 5, 3, 8, 5);
        assert_eq!(fmt_date_time(at), "Sun, 3 May 2026, 08:05");
        assert_eq!((fmt_month(at), fmt_month_long(at)), ("May ’26".into(), "May 2026".into()));
        // A phone in a third language gets English.
        let _phone = phone("de-DE");
        assert_eq!(fmt_date(at), "3 May 2026");
    }

    #[test]
    fn months_and_weekdays_are_complete() {
        for language in ["pl-PL", "en-GB"] {
            let _phone = phone(language);
            let months: HashSet<String> = (1..=12).map(|month| fmt_day(at(2026, month, 1, 0, 0))).collect();
            let long: HashSet<String> = (1..=12).map(|month| fmt_month_long(at(2026, month, 1, 0, 0))).collect();
            let days: HashSet<String> = (4..11).map(|day| fmt_date_time(at(2026, 5, day, 0, 0))[..3].into()).collect();
            assert_eq!((months.len(), long.len(), days.len()), (12, 12, 7), "{language}");
        }
    }

    #[test]
    fn formats_dates() {
        let _phone = phone("pl-PL");
        let at = at(2026, 5, 3, 8, 5);
        assert_eq!(fmt_date_time(at), "nd, 3 maj 2026, 08:05");
        assert_eq!((fmt_month(at), fmt_month_long(at)), ("maj 26".into(), "Maj 2026".into()));
    }
}

mod ledger {
    use super::*;

    /// Reference case: 450 km, 40 l at 3,50, petrol 6,69, reference 7,5 l/100 km.
    fn reference_case() -> Dataset {
        dataset(vec![LpgFill { volume_ml: 38_000, cost_gr: 13_300, ..start() }, fill("b", 7)], vec![])
    }

    #[test]
    fn computes_the_reference_interval_exactly() {
        let ledger = build_ledger(&reference_case());
        assert_eq!(ledger.intervals.len(), 1);
        let iv = &ledger.intervals[0];
        assert_eq!(iv.lpg_cost_gr, 14_000);
        assert_eq!(iv.consumption_cl100, 889);
        assert_eq!(iv.lpg_cost_per100_gr, 3111);
        assert_eq!(iv.hypo_gr, 22_579);
        assert_eq!(iv.gross_gr, 8579);
        assert_eq!(iv.hypo_per100_gr, 5018);
        assert_eq!(iv.saving_pct_bp, 3799);
    }

    #[test]
    fn deducts_petrol_purchases_without_adding_distance() {
        let mut data = reference_case();
        data.petrol.push(petrol(3, 3000));
        let t = totals(&data);
        assert_eq!((t.gross_gr, t.petrol_gr, t.net_gr), (8579, 3000, 5579));
        assert_eq!(t.measured_distance_m, 450_000);
        assert_eq!(build_ledger(&data).intervals[0].petrol_gr, 3000);
    }

    #[test]
    fn does_not_count_the_anchor_as_an_interval_or_its_cost() {
        let t = totals(&reference_case());
        assert_eq!((t.lpg_counted_gr, t.lpg_cash_gr, t.interval_count), (14_000, 27_300, 1));
    }

    #[test]
    fn handles_no_entries() {
        let t = totals(&dataset(vec![], vec![]));
        assert_eq!((t.net_gr, t.remaining_gr, t.progress_bp, t.consumption_cl100), (0, 360_000, 0, None));
    }

    #[test]
    fn keeps_negative_savings_visible() {
        let t = totals(&dataset(vec![start(), fill("b", 5)], vec![petrol(2, 50_000)]));
        assert_eq!(t.net_gr, 8579 - 50_000);
        assert!(t.progress_bp < 0);
        assert_eq!(t.remaining_gr, 360_000 + 50_000 - 8579);
        assert_eq!(t.balance_gr, -t.remaining_gr);
    }

    #[test]
    fn goes_past_a_hundred_percent() {
        let mut data = dataset(vec![start(), fill("b", 5)], vec![]);
        data.settings.install_cost_gr = 5000;
        let t = totals(&data);
        assert_eq!((t.progress_bp, t.remaining_gr, t.balance_gr), (17_158, 0, 3579));
    }

    #[test]
    fn merges_partial_fills_into_the_next_full_interval() {
        let partial = LpgFill { full: false, trip_m: Some(200_000), volume_ml: 15_000, cost_gr: 5250, ..fill("p", 3) };
        let closing = LpgFill { trip_m: Some(250_000), volume_ml: 25_000, cost_gr: 8750, ..fill("c", 7) };
        let ledger = build_ledger(&dataset(vec![start(), partial, closing], vec![]));
        assert_eq!(interval_ids(&ledger), ["c"]);
        let iv = &ledger.intervals[0];
        assert_eq!((iv.distance_m, iv.volume_ml, iv.lpg_cost_gr), (450_000, 40_000, 14_000));
        assert_eq!(iv.consumption_cl100, 889);
        assert_eq!(iv.fill_ids, ["p", "c"]);
        assert_eq!((role(&ledger, "p"), role(&ledger, "c")), (FillRole::Partial, FillRole::Closing));
    }

    #[test]
    fn uses_each_segments_own_petrol_price() {
        let first = LpgFill { full: false, trip_m: Some(100_000), petrol_price_milli: 6000, ..fill("p", 2) };
        let second = LpgFill { trip_m: Some(100_000), petrol_price_milli: 7000, ..fill("c", 4) };
        let ledger = build_ledger(&dataset(vec![start(), first, second], vec![]));
        // 100 km * 7.5 l/100 * 6.00 + 100 km * 7.5 * 7.00 = 45.00 + 52.50
        assert_eq!(ledger.intervals[0].hypo_gr, 9750);
        assert_eq!(ledger.intervals[0].petrol_price_milli, 6500);
    }

    #[test]
    fn leaves_fills_after_the_last_full_one_open() {
        let before = LpgFill { full: false, trip_m: None, ..fill("u", 0) };
        let anchor = LpgFill { trip_m: Some(123_000), ..fill("a", 1) };
        let open = LpgFill { full: false, ..fill("o", 3) };
        let ledger = build_ledger(&dataset(vec![before, anchor, open], vec![]));
        assert!(ledger.intervals.is_empty());
        assert_eq!(
            ["u", "a", "o"].map(|id| role(&ledger, id)),
            [FillRole::Unanchored, FillRole::Anchor, FillRole::Open]
        );
    }

    #[test]
    fn a_restart_discards_the_interval_and_anchors_the_next() {
        let restart = LpgFill { restart: true, trip_m: Some(900_000), ..fill("r", 5) };
        let ledger = build_ledger(&dataset(vec![start(), restart, fill("c", 9)], vec![]));
        assert_eq!(ledger.discarded.len(), 1);
        assert_eq!(ledger.discarded[0].closing_id, "r");
        assert_eq!(ledger.discarded[0].reason, DiscardReason::Restart);
        assert_eq!(role(&ledger, "r"), FillRole::Anchor);
        assert_eq!(interval_ids(&ledger), ["c"]);
    }

    #[test]
    fn an_unknown_distance_discards_the_interval() {
        let unknown = LpgFill { full: false, trip_m: None, ..fill("x", 2) };
        let ledger = build_ledger(&dataset(vec![start(), unknown, fill("y", 4)], vec![]));
        assert!(ledger.intervals.is_empty());
        assert_eq!(ledger.discarded[0].reason, DiscardReason::MissingDistance);
        assert_eq!(role(&ledger, "x"), FillRole::Discarded);
    }

    #[test]
    fn a_partial_restart_waits_for_the_next_full_fill() {
        let restart = LpgFill { full: false, restart: true, ..fill("pr", 2) };
        let ledger = build_ledger(&dataset(vec![start(), restart, fill("n", 4), fill("m", 8)], vec![]));
        assert_eq!((role(&ledger, "pr"), role(&ledger, "n")), (FillRole::Discarded, FillRole::Anchor));
        assert_eq!(interval_ids(&ledger), ["m"]);
    }

    #[test]
    fn a_forgotten_fill_added_later_rebuilds_the_intervals() {
        let last = LpgFill { trip_m: Some(400_000), ..fill("c", 10) };
        let before = build_ledger(&dataset(vec![last.clone(), start()], vec![]));
        assert_eq!(before.intervals[0].distance_m, 400_000);
        let after = build_ledger(&dataset(vec![last, start(), fill("b", 5)], vec![]));
        assert_eq!(interval_ids(&after), ["b", "c"]);
        assert_eq!(["start", "b", "c"].map(|id| after.serial(id)), [1, 2, 3]);
    }

    #[test]
    fn a_new_reference_recalculates_history_and_keeps_prices() {
        let hypo = |reference| {
            let mut data = dataset(vec![start(), LpgFill { petrol_price_milli: 6000, ..fill("b", 5) }], vec![]);
            data.settings.ref_consumption_ml100 = reference;
            let iv = build_ledger(&data).intervals[0].clone();
            assert_eq!(iv.petrol_price_milli, 6000);
            iv.hypo_gr
        };
        assert_eq!((hypo(7000), hypo(9000)), (18_900, 24_300));
    }

    #[test]
    fn totals_have_no_rounding_drift() {
        let mut fills = vec![start()];
        for i in 1..=3 {
            fills.push(LpgFill { trip_m: Some(100_100), petrol_price_milli: 6695, ..fill(&format!("i{i}"), i * 3) });
        }
        let data = dataset(fills, vec![]);
        let ledger = build_ledger(&data);
        // Per interval: 100.1 km * 7.5 * 6.695 / 100 = 50.2627125 zł.
        assert_eq!(ledger.intervals.iter().map(|i| i.hypo_gr).sum::<i64>(), 3 * 5026);
        assert_eq!(totals(&data).hypo_gr, 15_079); // 150.7881375 zł, rounded once
    }

    #[test]
    fn compares_with_the_previous_and_the_weighted_average() {
        let sized = |id, on, km: i64, l: i64| LpgFill { trip_m: Some(km * 1000), volume_ml: l * 1000, ..fill(id, on) };
        let fills = vec![start(), sized("b", 5, 400, 36), sized("c", 10, 500, 40), sized("d", 15, 450, 40)];
        let comparison = compare_interval(&build_ledger(&dataset(fills, vec![])), "d");
        assert_eq!(comparison.previous.map(|i| i.id).as_deref(), Some("c"));
        // (36 + 40) l / (400 + 500) km = 8,444
        assert_eq!(comparison.others_consumption_cl100, Some(844));
    }

    #[test]
    fn petrol_belongs_to_the_interval_it_was_bought_in() {
        let data = dataset(
            vec![start(), fill("b", 5), fill("c", 10)],
            vec![petrol(-3, 1000), petrol(7, 2000), petrol(12, 4000)],
        );
        let bought: Vec<i64> = build_ledger(&data).intervals.iter().map(|i| i.petrol_gr).collect();
        assert_eq!(bought, [0, 2000]);
        assert_eq!(totals(&data).petrol_gr, 7000); // cash model: every purchase counts
    }

    #[test]
    fn zero_distance_is_not_divided_by() {
        let data = dataset(vec![start(), LpgFill { trip_m: Some(0), ..fill("z", 1) }], vec![]);
        assert_eq!(build_ledger(&data).discarded[0].reason, DiscardReason::NoDistance);
        assert_eq!(totals(&data).consumption_cl100, None);
    }
}

/// A start and `n` weekly fills.
fn history(n: i64) -> Dataset {
    let mut fills = vec![start()];
    fills.extend((1..=n).map(|i| fill(&format!("i{i}"), i * 7)));
    dataset(fills, vec![])
}

mod forecast {
    use super::*;

    fn forecast(data: &Dataset, basis: Basis) -> Forecast {
        build_forecast(&build_ledger(data), &totals(data), &data.settings, basis)
    }

    fn close(a: f64, b: f64, tolerance: f64) {
        assert!((a - b).abs() < tolerance, "{a} is not {b}");
    }

    #[test]
    fn needs_a_measured_interval() {
        let f = forecast(&history(0), Basis::All);
        assert_eq!((f.confidence, f.base, f.projections.len()), (Confidence::None, None, 0));
    }

    #[test]
    fn little_data_is_low_confidence() {
        let f = forecast(&history(1), Basis::All);
        assert_eq!(f.confidence, Confidence::Low);
        // 85.79 zł per 450 km = 19.064 gr/km; 3600 - 85.79 = 3514.21 zł
        let base = f.base.unwrap();
        close(base.gr_per_km, 19.064, 0.005);
        close(base.remaining_km.unwrap(), 351_421.0 / 19.0639, 5.0);
        assert_eq!((f.optimistic, f.rough_months), (None, None));
        assert_eq!(f.projections, [(1000, 19_064), (5000, 95_319), (10_000, 190_639)]);
    }

    #[test]
    fn savings_per_km_are_net_of_petrol() {
        let mut data = history(6);
        data.petrol = vec![petrol(12, 3000), petrol(26, 3000), petrol(40, 3000)];
        let f = forecast(&data, Basis::All);
        close(f.all.unwrap().gr_per_km, (6.0 * 8578.75 - 9000.0) / 2700.0, 0.001);
        assert_eq!(f.confidence, Confidence::Medium);
        assert!(f.rough_months.is_some());
    }

    #[test]
    fn recent_intervals_are_compared_with_the_whole_history() {
        let mut data = history(8);
        data.fills.iter_mut().rev().take(3).for_each(|f| f.cost_gr = 10_000);
        let f = forecast(&data, Basis::Recent);
        assert_eq!(f.basis, Basis::Recent);
        assert!(f.recent.unwrap().gr_per_km > f.all.unwrap().gr_per_km);
        let rates = [f.pessimistic, f.base, f.optimistic].map(|s| s.unwrap().gr_per_km);
        assert!(rates.is_sorted(), "{rates:?}");
    }

    #[test]
    fn falls_back_to_the_whole_history() {
        let f = forecast(&history(3), Basis::Recent);
        assert_eq!((f.recent, f.basis), (None, Basis::All));
    }

    #[test]
    fn a_loss_never_pays_back() {
        let mut data = history(2);
        data.petrol.push(petrol(3, 100_000));
        let base = forecast(&data, Basis::All).base.unwrap();
        assert!(base.gr_per_km < 0.0);
        assert_eq!(base.remaining_km, None);
    }

    #[test]
    fn nothing_remains_once_paid_back() {
        let mut data = history(3);
        data.settings.install_cost_gr = 10_000;
        let f = forecast(&data, Basis::All);
        assert!(f.paid_back);
        assert_eq!(f.base.unwrap().remaining_km, Some(0.0));
    }

    #[test]
    fn confidence_grows_with_intervals_and_distance() {
        let found = [(0, 0.0), (2, 5000.0), (5, 1000.0), (5, 3000.0), (10, 6000.0)].map(|(n, km)| confidence_of(n, km));
        use Confidence::*;
        assert_eq!(found, [None, Low, Low, Medium, High]);
    }

    #[test]
    fn simulates_other_prices() {
        let input = SimulationInput {
            lpg_price_milli: 3500,
            petrol_price_milli: 6690,
            lpg_consumption_cl100: 889,
            ref_consumption_ml100: 7500,
            petrol_per100_gr: 0.0,
            remaining_gr: 360_000,
        };
        let r = simulate(input);
        close(r.lpg_per100_gr, 3111.5, 0.05);
        close(r.petrol_only_per100_gr, 5017.5, 0.05);
        close(r.remaining_km.unwrap(), 360_000.0 / (5017.5 - 3111.5) * 100.0, 5.0);
        assert_eq!(simulate(SimulationInput { lpg_price_milli: 9000, ..input }).remaining_km, None);
    }
}

mod periods {
    use super::*;

    fn now() -> i64 {
        at(2026, 5, 20, 10, 0)
    }

    fn resolve(preset: Preset) -> (Range, Range) {
        let resolved = resolve_range(preset, now(), (0, 0));
        (resolved.range.unwrap(), resolved.previous.unwrap())
    }

    #[test]
    fn presets_have_comparable_previous_ranges() {
        let (week, before) = resolve(Preset::Days7);
        assert_eq!(week, Range { start: at(2026, 5, 14, 0, 0), end: at(2026, 5, 21, 0, 0) });
        assert_eq!(before.end, week.start);
        let (month, before) = resolve(Preset::Month);
        assert_eq!(month.start, at(2026, 5, 1, 0, 0));
        // 1–20 April
        assert_eq!(before, Range { start: at(2026, 4, 1, 0, 0), end: at(2026, 4, 21, 0, 0) });
        assert_eq!(resolve(Preset::PreviousMonth).0.start, at(2026, 4, 1, 0, 0));
        assert_eq!(resolve(Preset::Year).1.start, at(2025, 1, 1, 0, 0));
        assert_eq!(resolve_range(Preset::All, now(), (0, 0)).range, None);
    }

    #[test]
    fn a_range_of_ones_own_works_in_any_order() {
        let (first, last) = (at(2026, 5, 1, 9, 0), at(2026, 5, 10, 9, 0));
        let resolved = resolve_range(Preset::Custom, now(), (last, first));
        let range = Range { start: at(2026, 5, 1, 0, 0), end: at(2026, 5, 11, 0, 0) };
        assert_eq!(resolved.range, Some(range));
        assert_eq!(resolved.previous.unwrap().end, range.start);
    }

    #[test]
    fn intervals_count_when_closed_and_petrol_when_bought() {
        let last = LpgFill { trip_m: Some(300_000), volume_ml: 30_000, ..fill("c", 20) };
        let data = dataset(vec![start(), fill("b", 10), last], vec![petrol(15, 2500), petrol(25, 1000)]);
        let s = period_stats(&build_ledger(&data), Some(Range { start: day(12), end: day(30) }));
        assert_eq!(s.intervals.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["c"]);
        assert_eq!((s.petrol_gr, s.distance_m, s.lpg_cash_gr), (3500, 300_000, 14_000));
        assert_eq!(s.consumption_cl100, Some(1000));
    }

    #[test]
    fn average_consumption_is_weighted() {
        let short = LpgFill { trip_m: Some(100_000), volume_ml: 12_000, ..fill("a", 5) };
        let long = LpgFill { trip_m: Some(900_000), volume_ml: 72_000, ..fill("b", 10) };
        let s = period_stats(&build_ledger(&dataset(vec![start(), short, long], vec![])), None);
        // 84 l / 1000 km, not (12 + 8) / 2 = 10
        assert_eq!(s.consumption_cl100, Some(840));
        assert_eq!((s.min_consumption_cl100, s.max_consumption_cl100), (Some(800), Some(1200)));
    }

    #[test]
    fn a_period_without_events_is_empty() {
        let s = period_stats(&build_ledger(&history(2)), Some(Range { start: day(100), end: day(130) }));
        assert!(s.empty);
        assert_eq!((s.net_gr, s.consumption_cl100, s.cost_per100_gr), (0, None, None));
    }

    #[test]
    fn months_without_entries_are_listed_too() {
        let mut data = dataset(vec![start(), fill("b", 0)], vec![]);
        data.fills[0].at = at(2026, 1, 5, 0, 0);
        data.fills[1].at = at(2026, 4, 5, 0, 0);
        let months = monthly_buckets(&build_ledger(&data), None, now());
        assert_eq!(months.len(), 4);
        assert!(months[1].stats.empty);
        assert_eq!(months[3].stats.gross_gr, 8579);
    }

    #[test]
    fn savings_add_up_over_time_and_reach_milestones() {
        let _phone = phone("pl-PL");
        let mut data = history(2);
        data.petrol.push(petrol(3, 3000));
        let series = cumulative_series(&build_ledger(&data));
        assert_eq!(series.iter().map(|p| p.net_gr).collect::<Vec<_>>(), [0, -3000, 5579, 2 * 8579 - 3000]);
        let marks = milestones(&series, 360_000);
        // After day 7 the balance is 55,79 zł; 100 zł is crossed on day 14.
        assert_eq!((marks[0].threshold_gr, marks[0].reached_at), (10_000, Some(day(14))));
        assert_eq!(marks.iter().find(|m| m.threshold_gr == 360_000).unwrap().reached_at, None);
    }

    #[test]
    fn finds_the_best_and_the_worst_interval() {
        let good = LpgFill { cost_gr: 10_000, ..fill("good", 5) };
        let bad = LpgFill { cost_gr: 20_000, ..fill("bad", 10) };
        let (best, worst) = best_and_worst(&build_ledger(&dataset(vec![start(), good, bad], vec![]))).unwrap();
        assert_eq!((best.id.as_str(), worst.id.as_str()), ("good", "bad"));
        assert!(best_and_worst(&build_ledger(&history(1))).is_none());
    }

    #[test]
    fn computes_relative_change() {
        assert_eq!(change_bp(150, Some(100)), Some(5000));
        assert_eq!(change_bp(-50, Some(-100)), Some(5000));
        assert_eq!((change_bp(10, Some(0)), change_bp(10, None)), (None, None));
    }
}

mod csv {
    use super::*;

    fn sample() -> Dataset {
        let noted = "Trasa „Kraków–Zakopane”, korki\nwiele \"cudzysłowów\"";
        let mut data = dataset(
            vec![
                LpgFill { trip_m: None, note: "Start, pełny bak".into(), ..fill("a", 0) },
                LpgFill { note: noted.into(), odometer_km: Some(123_456), ..fill("b", 5) },
                LpgFill {
                    full: false,
                    trip_m: Some(123_400),
                    volume_ml: 12_345,
                    cost_gr: 4321,
                    price_milli: 3499,
                    ..fill("c", 9)
                },
                LpgFill { restart: true, ..fill("d", 12) },
            ],
            vec![
                PetrolPurchase {
                    volume_ml: Some(4480),
                    price_milli: Some(6690),
                    note: "Orlen; zimny start".into(),
                    ..petrol(3, 3000)
                },
                petrol(8, 5000),
            ],
        );
        data.settings.car_name = "Rodzinne kombi „Zielony”".into();
        data.settings.install_date = Some(day(-30));
        data.settings.ref_consumption_ml100 = 7550;
        data.settings.last_lpg_price_milli = Some(3499);
        data.settings.theme = ThemeChoice::Dark;
        data.settings.dashboard_hidden = vec!["delta".into(), "balance".into()];
        data
    }

    #[test]
    fn round_trips_every_record_and_setting() {
        let _phone = phone("pl-PL");
        let data = sample();
        let text = export_csv(&data, day(20));
        assert!(text.starts_with("\u{feff}record,id,datetime"));
        let parsed = parse_csv(&text);
        assert_eq!((parsed.errors.len(), parsed.warnings.len()), (0, 0));
        assert_eq!((parsed.version, parsed.exported_at), (Some(1), Some(day(20))));
        let plan = plan_import(&dataset(vec![], vec![]), &parsed, ImportMode::Replace);
        assert_eq!(plan.result, data);
    }

    #[test]
    fn quotes_commas_quotes_and_newlines() {
        let _phone = phone("pl-PL");
        let text = export_csv(&sample(), 0);
        assert!(text.contains("\"Trasa „Kraków–Zakopane”, korki\nwiele \"\"cudzysłowów\"\"\""));
        let parsed = parse_csv(&text);
        assert_eq!(parsed.fills.iter().find(|fill| fill.id == "b").unwrap().note, sample().fills[1].note);
    }

    #[test]
    fn accepts_a_file_edited_in_a_spreadsheet() {
        let _phone = phone("pl-PL");
        let parsed = parse_csv(
            "record;id;datetime;amount_pln;litres;price_pln_per_l;trip_km;full_tank;restart;petrol_price_pln_per_l;note\n\
             lpg;x1;2026-03-01T10:00:00+01:00;140,00;40,000;3,50;;true;false;6,69;\"Pierwszy; pełny\"\n\
             lpg;x2;2026-03-08T10:00:00+01:00;140,00;40,000;3,50;450,5;tak;nie;6,69;\n\
             petrol;y1;2026-03-05;30,00;;;;;;;",
        );
        assert_eq!(parsed.errors, Vec::<String>::new());
        assert_eq!(parsed.fills[1].trip_m, Some(450_500));
        assert_eq!(parsed.fills[0].note, "Pierwszy; pełny");
        assert_eq!(parsed.petrol[0].cost_gr, 3000);
        assert!(parsed.warnings[0].contains("lpgtracker-csv"));
    }

    #[test]
    fn says_what_is_wrong_with_a_file() {
        let _phone = phone("pl-PL");
        assert!(parse_csv("").errors[0].contains("pusty"));
        assert!(parse_csv("a,b,c\n1,2,3").errors[0].contains("nie jest plik"));
        let bad = parse_csv(
            "record,id,datetime,amount_pln,litres,petrol_price_pln_per_l,full_tank,restart\n\
             lpg,1,nie-data,140,40,6.69,true,false\n\
             lpg,2,2026-01-01T10:00:00Z,abc,40,6.69,true,false\n\
             lpg,3,2026-01-01T10:00:00Z,140,0,6.69,true,false\n\
             lpg,3,2026-01-02T10:00:00Z,140,40,6.69,true,false\n\
             lpg,4,2026-01-02T10:00:00Z,140,40,6.69,może,false\n",
        );
        let wanted = [
            "Wiersz 2: niepoprawna data",
            "Wiersz 3: niepoprawna liczba",
            "Wiersz 4: liczba litrów",
            "Wiersz 5: identyfikator 3",
            "Wiersz 6: kolumny full_tank",
        ];
        assert_eq!(bad.errors.len(), wanted.len(), "{:?}", bad.errors);
        for (error, wanted) in bad.errors.iter().zip(wanted) {
            assert!(error.starts_with(wanted), "{error}");
        }
    }

    #[test]
    fn names_the_line_also_after_empty_lines_and_windows_line_ends() {
        let _phone = phone("pl-PL");
        let text = "record,id,datetime,note\r\n\r\npetrol,1,2026-01-01,\"dwie\r\nlinie\"\r\npetrol,2,zle,\r\n";
        let errors = parse_csv(text).errors;
        assert!(errors.iter().any(|error| error.starts_with("Wiersz 5: niepoprawna data")), "{errors:?}");
    }

    #[test]
    fn refuses_a_newer_format() {
        let _phone = phone("pl-PL");
        assert!(!parse_csv("record,id,key,value\nmeta,,format,lpgtracker-csv\nmeta,,version,99\n").ok());
    }

    #[test]
    fn reads_timestamps_with_and_without_a_zone() {
        let noon = 1_792_585_920_000;
        assert_eq!(parse_iso("2026-10-21T14:32:00.000+02:00"), Some(noon));
        assert_eq!(parse_iso("2026-10-21T12:32:00Z"), Some(noon));
        assert_eq!(parse_iso("2026-10-21 07:32-0500"), Some(noon));
        assert_eq!(parse_iso("2026-10-21"), Some(at(2026, 10, 21, 0, 0)));
        for wrong in
            ["2026-13-01", "2026-02-31", "2026-10-21T25:00", "2026-10-21T10:00+1", "21.10.2026", "2026-10-21x", "ą"]
        {
            assert_eq!(parse_iso(wrong), None, "{wrong}");
        }
        let at = at(2026, 7, 1, 8, 5) + 3007;
        assert_eq!(parse_iso(&iso_local(at)), Some(at));
    }

    #[test]
    fn merging_adds_what_is_new_and_keeps_the_newer_edit() {
        let _phone = phone("pl-PL");
        let existing = sample();
        let mut incoming = parse_csv(&export_csv(&existing, 0));
        incoming.fills[1].note = "poprawione".into();
        incoming.fills[1].updated_at += 1000;
        incoming.fills[2].note = "stare".into();
        incoming.fills[2].updated_at -= 1000;
        // The same fill under a different id, typed on two phones.
        incoming.fills.push(LpgFill { id: "dup".into(), ..existing.fills[3].clone() });
        incoming.petrol.push(petrol(30, 2000));

        let plan = plan_import(&existing, &incoming, ImportMode::Merge);
        assert_eq!((plan.added, plan.updated, plan.kept_existing, plan.probable_duplicates), (1, 1, 1, 1));
        assert_eq!(plan.identical, existing.entries() - 2);
        assert_eq!(plan.result.fills[1].note, "poprawione");
        assert_eq!(plan.result.fills[2].note, "");
        assert_eq!(plan.result.petrol.len(), 3);
    }

    #[test]
    fn replacing_keeps_only_the_backup_folder() {
        let _phone = phone("pl-PL");
        let mut existing = sample();
        existing.settings.backup_dir_uri = Some("content://folder".into());
        let incoming = parse_csv(&export_csv(&dataset(vec![start()], vec![]), 0));
        let plan = plan_import(&existing, &incoming, ImportMode::Replace);
        assert_eq!((plan.result.entries(), plan.removed), (1, 6));
        assert_eq!(plan.result.settings.backup_dir_uri.as_deref(), Some("content://folder"));
        assert!(plan.result.settings.onboarded);
    }

    #[test]
    fn importing_the_same_file_again_changes_nothing() {
        let _phone = phone("pl-PL");
        let existing = sample();
        let plan = plan_import(&existing, &parse_csv(&export_csv(&existing, 0)), ImportMode::Merge);
        assert_eq!(plan.identical, existing.entries());
        assert_eq!(plan.result, existing);
    }

    #[test]
    fn the_documented_example_gives_the_documented_results() {
        let _phone = phone("pl-PL");
        let docs = include_str!("../../docs/CSV_FORMAT.md");
        let example = docs.split("```csv\n").nth(1).and_then(|rest| rest.split("```").next()).unwrap();
        let parsed = parse_csv(example);
        assert_eq!(parsed.errors, Vec::<String>::new());
        let data = plan_import(&Dataset::default(), &parsed, ImportMode::Replace).result;
        let ledger = build_ledger(&data);
        assert_eq!((ledger.intervals[0].consumption_cl100, ledger.intervals[0].hypo_gr), (889, 22_579));
        assert_eq!((totals(&data).gross_gr, totals(&data).net_gr), (8579, 5579));
    }
}

mod validation {
    use super::*;

    fn draft() -> LpgDraft {
        LpgDraft {
            at: now(),
            trip_m: Some(450_000),
            volume_ml: Some(40_000),
            cost_gr: Some(14_000),
            price_milli: Some(3500),
            petrol_price_milli: Some(6690),
            full: true,
            restart: false,
            is_first: false,
        }
    }

    fn fields(draft: LpgDraft, errors: bool) -> Vec<Field> {
        let issues = validate_lpg(&draft, &car());
        issues.into_iter().filter(|i| i.error == errors).map(|i| i.field).collect()
    }

    #[test]
    fn a_normal_fill_has_no_issues() {
        assert_eq!(validate_lpg(&draft(), &car()), []);
    }

    #[test]
    fn volume_amount_and_petrol_price_are_needed() {
        let _phone = phone("pl-PL");
        let empty = LpgDraft { volume_ml: None, cost_gr: Some(0), petrol_price_milli: None, ..draft() };
        assert_eq!(fields(empty, true), [Field::Volume, Field::Cost, Field::PetrolPrice]);
    }

    #[test]
    fn distance_is_needed_unless_measurement_starts() {
        let _phone = phone("pl-PL");
        let unknown = LpgDraft { trip_m: None, ..draft() };
        assert_eq!(fields(unknown.clone(), true), [Field::Trip]);
        assert_eq!(fields(LpgDraft { trip_m: Some(0), ..draft() }, true), [Field::Trip]);
        assert_eq!(fields(LpgDraft { is_first: true, ..unknown.clone() }, true), []);
        assert_eq!(fields(LpgDraft { restart: true, ..unknown }, true), []);
    }

    #[test]
    fn warns_about_odd_values() {
        let _phone = phone("pl-PL");
        let warned = |draft| fields(draft, false);
        assert_eq!(warned(LpgDraft { price_milli: Some(35_000), ..draft() }), [Field::Price]);
        assert_eq!(warned(LpgDraft { petrol_price_milli: Some(669), ..draft() }), [Field::PetrolPrice]);
        assert_eq!(warned(LpgDraft { volume_ml: Some(75_000), ..draft() }), [Field::Volume]);
        assert_eq!(warned(LpgDraft { volume_ml: Some(64_000), trip_m: Some(600_000), ..draft() }), []);
        assert_eq!(warned(LpgDraft { trip_m: Some(1_500_000), ..draft() }), [Field::Trip]);
        assert_eq!(warned(LpgDraft { trip_m: Some(100_000), ..draft() }), [Field::Trip]);
        assert_eq!(warned(LpgDraft { at: now() + DAY, ..draft() }), [Field::At]);
    }

    #[test]
    fn petrol_needs_only_the_amount() {
        let _phone = phone("pl-PL");
        assert_eq!(validate_petrol(now(), Some(3000), None), []);
        assert_eq!(validate_petrol(now(), None, Some(6690))[0].field, Field::Cost);
    }

    #[test]
    fn ids_are_unique() {
        let (a, b) = (new_id("lpg"), new_id("lpg"));
        assert!(a.starts_with("lpg_") && a.len() > 15, "{a}");
        assert_ne!(a, b);
    }
}
