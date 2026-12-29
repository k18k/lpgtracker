//! The report as a PDF: the balance, a chart and every measurement.

use uxpdf::prelude::*;

use super::store::Snapshot;
use crate::domain::format::*;
use crate::domain::periods::cumulative_series;

const GREEN: Color = Color::hex(0x0A3A2A);

/// What stands in the report, as it is printed.
pub struct Report {
    car: String,
    made: String,
    saved: String,
    progress: String,
    facts: Vec<(&'static str, String)>,
    savings: Vec<(String, f64)>,
    fills: Vec<[String; 6]>,
    petrol: Vec<[String; 3]>,
}

impl Report {
    pub fn new(now: &Snapshot, at: i64) -> Report {
        let (totals, settings) = (&now.totals, &now.data.settings);
        let dash = || "—".to_string();
        let fills = now.ledger.fills.iter().rev().map(|fill| {
            let result = now.ledger.interval(&fill.id);
            [
                fmt_date(fill.at),
                fill.trip_m.map_or_else(dash, |m| fmt_km(m, 0)),
                fmt_litres(fill.volume_ml),
                zl(fill.cost_gr),
                result.map_or_else(dash, |result| fmt_consumption(result.consumption_cl100)),
                result.map_or_else(dash, |result| zl_signed(result.gross_gr)),
            ]
        });
        let mut petrol: Vec<_> = now.data.petrol.iter().collect();
        petrol.sort_by_key(|purchase| std::cmp::Reverse(purchase.at));
        let petrol = petrol.into_iter().map(|purchase| {
            [fmt_date(purchase.at), purchase.volume_ml.map_or_else(dash, fmt_litres), zl(purchase.cost_gr)]
        });
        Report {
            car: settings.car_name.clone(),
            made: fmt_date(at),
            saved: zl(totals.net_gr),
            progress: fmt_percent(totals.progress_bp, 1),
            facts: vec![
                ("Koszt instalacji", zl(totals.install_cost_gr)),
                ("Bilans inwestycji", zl_signed(totals.balance_gr)),
                ("Zmierzony dystans", fmt_km(totals.measured_distance_m, 0)),
                ("Średnie spalanie LPG", totals.consumption_cl100.map_or_else(dash, fmt_consumption)),
                ("Wydane na LPG", zl(totals.lpg_cash_gr)),
                ("Dokupiona benzyna", zl(totals.petrol_gr)),
            ],
            savings: cumulative_series(&now.ledger)
                .iter()
                .map(|point| (fmt_day(point.at), point.net_gr as f64 / 100.0))
                .collect(),
            fills: fills.collect(),
            petrol: petrol.collect(),
        }
    }

    pub fn pdf(self) -> Result<Vec<u8>, String> {
        Savings(self).bytes().map_err(|error| error.to_string())
    }
}

#[pdf(theme = Theme::new(GREEN), title = format!("Zwrot LPG: {}", report.car), language = "pl")]
fn Savings(report: Report) {
    let has_chart = report.savings.len() > 1;
    let savings = report.savings.clone();
    uxpdf! {
        EachPage(page, pages) {
            Text { place: Place::BottomRight, offset_x: -24, font_size: 8, color: Color::MUTED, "{page} / {pages}" }
        }
        Text { font_size: 9, color: Color::MUTED, "Zwrot LPG · raport z {report.made}" }
        Heading { "{report.car}" }
        View { padding: 20, gap: 4, background: GREEN, corner_radius: 12,
            Text { font_size: 10, color: Color::WHITE, "Oszczędności netto" }
            Text { font_size: 34, bold: true, color: Color::hex(0xFFDD1F), "{report.saved}" }
            Text { font_size: 10, color: Color::WHITE, "{report.progress} kosztu instalacji" }
        }
        Table { columns: [Column::share(1), Column::fit().end()],
            for (name, value) in &report.facts {
                TableRow { "{name}" "{value}" }
            }
        }
        if has_chart {
            Heading { level: 2, "Oszczędności narastająco, zł" }
            LineChart { data: savings, height: 140, alt: "Oszczędności po każdym wpisie" }
        }
        Heading { level: 2, "Tankowania LPG" }
        Table { columns: [Column::share(1), Column::fit().end(), Column::fit().end(), Column::fit().end(), Column::fit().end(), Column::fit().end()],
            TableHead { "Data" "Dystans" "LPG" "Kwota" "Spalanie" "Oszczędność" }
            for [date, trip, volume, cost, consumption, saved] in &report.fills {
                TableRow { "{date}" "{trip}" "{volume}" "{cost}" "{consumption}" "{saved}" }
            }
        }
        if !report.petrol.is_empty() {
            Heading { level: 2, "Zakupy benzyny" }
            Table { columns: [Column::share(1), Column::fit().end(), Column::fit().end()],
                TableHead { "Data" "Benzyna" "Kwota" }
                for [date, volume, cost] in &report.petrol {
                    TableRow { "{date}" "{volume}" "{cost}" }
                }
            }
        }
    }
}
