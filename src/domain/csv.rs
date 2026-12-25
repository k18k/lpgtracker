//! The app's CSV, format "lpgtracker-csv", version 1. Documented in docs/CSV_FORMAT.md.
//!
//! One table, one row per record, the `record` column says what the row is:
//! meta | setting | lpg | petrol. RFC 4180 quoting, UTF-8 with BOM, comma delimiter,
//! dot as the decimal separator in exported numbers, ISO 8601 timestamps with offset.
//! The importer also accepts ';' as delimiter and decimal commas.

use std::collections::{HashMap, HashSet};

use super::money::{parse_decimal, price_from_cost, to_plain_decimal};
use super::time::{MINUTE, from_local, from_utc, local};
use super::types::{Dataset, LpgFill, PetrolPurchase, Settings, ThemeChoice};

pub const FORMAT: &str = "lpgtracker-csv";
pub const VERSION: i64 = 1;

const COLUMNS: [&str; 16] = [
    "record",
    "id",
    "datetime",
    "amount_pln",
    "litres",
    "price_pln_per_l",
    "trip_km",
    "full_tank",
    "restart",
    "petrol_price_pln_per_l",
    "odometer_km",
    "note",
    "created_at",
    "updated_at",
    "key",
    "value",
];

// ---------- writing ----------

/// ISO 8601 in local time with explicit offset, e.g. 2026-10-21T14:32:00.000+02:00
pub fn iso_local(ms: i64) -> String {
    let d = local(ms);
    let sign = if d.offset < 0 { '-' } else { '+' };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{sign}{:02}:{:02}",
        d.year,
        d.month + 1,
        d.day,
        d.hour,
        d.minute,
        d.second,
        d.milli,
        d.offset.abs() / 60,
        d.offset.abs() % 60
    )
}

fn quote(value: &str) -> String {
    let spaces = value.starts_with(char::is_whitespace) || value.ends_with(char::is_whitespace);
    if spaces || value.contains(['"', ',', ';', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn line(cells: &[(&str, String)]) -> String {
    let cell = |column: &&str| {
        cells.iter().find(|(name, _)| name == column).map(|(_, value)| quote(value)).unwrap_or_default()
    };
    COLUMNS.iter().map(cell).collect::<Vec<_>>().join(",")
}

fn number(value: Option<i64>, scale: usize) -> String {
    value.map(|value| to_plain_decimal(value, scale)).unwrap_or_default()
}

fn settings_to_pairs(s: &Settings) -> [(&'static str, String); 11] {
    let theme = match s.theme {
        ThemeChoice::System => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    };
    [
        ("car_name", s.car_name.clone()),
        ("install_cost_pln", number(Some(s.install_cost_gr), 2)),
        ("install_date", s.install_date.map(iso_local).unwrap_or_default()),
        ("ref_consumption_l_per_100km", number(Some(s.ref_consumption_ml100), 3)),
        ("tank_capacity_l", number(s.tank_capacity_ml, 3)),
        ("tank_fill_pct", s.tank_fill_pct.to_string()),
        ("last_lpg_price_pln_per_l", number(s.last_lpg_price_milli, 3)),
        ("last_petrol_price_pln_per_l", number(s.last_petrol_price_milli, 3)),
        ("recent_window", s.recent_window.to_string()),
        ("theme", theme.to_string()),
        ("dashboard_hidden", s.dashboard_hidden.join("|")),
    ]
}

pub fn export_csv(data: &Dataset, now: i64) -> String {
    let pair = |record: &str, key: &str, value: String| {
        line(&[("record", record.into()), ("key", key.into()), ("value", value)])
    };
    let mut rows = vec![
        COLUMNS.join(","),
        pair("meta", "format", FORMAT.into()),
        pair("meta", "version", VERSION.to_string()),
        pair("meta", "exported_at", iso_local(now)),
        pair("meta", "units", "PLN; litres; km; dot decimal separator".into()),
    ];
    rows.extend(settings_to_pairs(&data.settings).into_iter().map(|(key, value)| pair("setting", key, value)));

    let mut fills: Vec<&LpgFill> = data.fills.iter().collect();
    fills.sort_by_key(|f| (f.at, f.created_at));
    rows.extend(fills.into_iter().map(|f| {
        line(&[
            ("record", "lpg".into()),
            ("id", f.id.clone()),
            ("datetime", iso_local(f.at)),
            ("amount_pln", number(Some(f.cost_gr), 2)),
            ("litres", number(Some(f.volume_ml), 3)),
            ("price_pln_per_l", number(Some(f.price_milli), 3)),
            ("trip_km", number(f.trip_m, 3)),
            ("full_tank", f.full.to_string()),
            ("restart", f.restart.to_string()),
            ("petrol_price_pln_per_l", number(Some(f.petrol_price_milli), 3)),
            ("odometer_km", number(f.odometer_km, 0)),
            ("note", f.note.clone()),
            ("created_at", iso_local(f.created_at)),
            ("updated_at", iso_local(f.updated_at)),
        ])
    }));
    let mut petrol: Vec<&PetrolPurchase> = data.petrol.iter().collect();
    petrol.sort_by_key(|p| (p.at, p.created_at));
    rows.extend(petrol.into_iter().map(|p| {
        line(&[
            ("record", "petrol".into()),
            ("id", p.id.clone()),
            ("datetime", iso_local(p.at)),
            ("amount_pln", number(Some(p.cost_gr), 2)),
            ("litres", number(p.volume_ml, 3)),
            ("price_pln_per_l", number(p.price_milli, 3)),
            ("note", p.note.clone()),
            ("created_at", iso_local(p.created_at)),
            ("updated_at", iso_local(p.updated_at)),
        ])
    }));
    format!("\u{feff}{}\r\n", rows.join("\r\n"))
}

// ---------- reading ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub fields: Vec<String>,
    /// The line it starts on, from 1.
    pub line: usize,
}

/// Splits RFC 4180 text into records; empty lines are left out.
pub fn tokenize(text: &str, delimiter: char) -> Vec<Record> {
    let mut records = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let (mut line, mut first_line) = (1, 1);
    let mut chars = text.chars().peekable();
    let finish = |fields: &mut Vec<String>, field: &mut String, line: usize, records: &mut Vec<Record>| {
        fields.push(std::mem::take(field));
        let fields = std::mem::take(fields);
        if fields.len() > 1 || !fields[0].is_empty() {
            records.push(Record { fields, line });
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted => {
                if chars.next_if_eq(&'"').is_some() {
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            _ if quoted => {
                line += usize::from(c == '\n');
                field.push(c);
            }
            '"' if field.is_empty() => quoted = true,
            '\r' | '\n' => {
                if c == '\r' {
                    chars.next_if_eq(&'\n');
                }
                finish(&mut fields, &mut field, first_line, &mut records);
                line += 1;
                first_line = line;
            }
            _ if c == delimiter => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !fields.is_empty() {
        finish(&mut fields, &mut field, first_line, &mut records);
    }
    records
}

/// The settings a file names; the others stay as they are.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsPatch {
    pub car_name: Option<String>,
    pub install_cost_gr: Option<i64>,
    pub install_date: Option<Option<i64>>,
    pub ref_consumption_ml100: Option<i64>,
    pub tank_capacity_ml: Option<Option<i64>>,
    pub tank_fill_pct: Option<i64>,
    pub last_lpg_price_milli: Option<Option<i64>>,
    pub last_petrol_price_milli: Option<Option<i64>>,
    pub recent_window: Option<i64>,
    pub theme: Option<ThemeChoice>,
    pub dashboard_hidden: Option<Vec<String>>,
}

impl SettingsPatch {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn apply(&self, s: &mut Settings) {
        fn put<T: Clone>(target: &mut T, value: &Option<T>) {
            if let Some(value) = value {
                *target = value.clone();
            }
        }
        put(&mut s.car_name, &self.car_name);
        put(&mut s.install_cost_gr, &self.install_cost_gr);
        put(&mut s.install_date, &self.install_date);
        put(&mut s.ref_consumption_ml100, &self.ref_consumption_ml100);
        put(&mut s.tank_capacity_ml, &self.tank_capacity_ml);
        put(&mut s.tank_fill_pct, &self.tank_fill_pct);
        put(&mut s.last_lpg_price_milli, &self.last_lpg_price_milli);
        put(&mut s.last_petrol_price_milli, &self.last_petrol_price_milli);
        put(&mut s.recent_window, &self.recent_window);
        put(&mut s.theme, &self.theme);
        put(&mut s.dashboard_hidden, &self.dashboard_hidden);
    }
}

/// What a file holds. It may be imported only when there are no `errors`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedCsv {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub version: Option<i64>,
    pub exported_at: Option<i64>,
    pub settings: SettingsPatch,
    pub fills: Vec<LpgFill>,
    pub petrol: Vec<PetrolPurchase>,
}

impl ParsedCsv {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// When the first and the last entry happened.
    pub fn date_bounds(&self) -> Option<(i64, i64)> {
        let times = || self.fills.iter().map(|f| f.at).chain(self.petrol.iter().map(|p| p.at));
        Some((times().min()?, times().max()?))
    }
}

/// Parses ISO 8601; a timestamp without offset is read as local time.
pub fn parse_iso(text: &str) -> Option<i64> {
    /// Takes exactly `count` digits from the front.
    fn digits(rest: &mut &str, count: usize) -> Option<i64> {
        let (head, tail) = rest.split_at_checked(count)?;
        *rest = tail;
        head.bytes().all(|c| c.is_ascii_digit()).then(|| head.parse().ok())?
    }
    fn skip(rest: &mut &str, wanted: &[char]) -> bool {
        match rest.strip_prefix(wanted) {
            Some(tail) => {
                *rest = tail;
                true
            }
            None => false,
        }
    }

    let mut rest = text.trim();
    let year = digits(&mut rest, 4)?;
    let month = skip(&mut rest, &['-']).then(|| digits(&mut rest, 2))??;
    let day = skip(&mut rest, &['-']).then(|| digits(&mut rest, 2))??;
    let (mut hour, mut minute, mut second, mut milli) = (0, 0, 0, 0);
    if rest.starts_with('T') || rest.starts_with(' ') && rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
        rest = &rest[1..];
        hour = digits(&mut rest, 2)?;
        minute = skip(&mut rest, &[':']).then(|| digits(&mut rest, 2))??;
        if skip(&mut rest, &[':']) {
            second = digits(&mut rest, 2)?;
            if skip(&mut rest, &['.']) {
                let length = rest.bytes().take_while(u8::is_ascii_digit).count();
                if !(1..=3).contains(&length) {
                    return None;
                }
                milli = digits(&mut rest, length)? * 10_i64.pow(3 - length as u32);
            }
        }
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let fine = second * 1000 + milli;
    let mut zone = rest.trim_start();
    if zone.is_empty() {
        return Some(from_local(year, month - 1, day, hour, minute) + fine);
    }
    let mut offset = 0;
    if zone != "Z" {
        let sign = if skip(&mut zone, &['-']) { -1 } else { skip(&mut zone, &['+']).then_some(1)? };
        let hours = digits(&mut zone, 2)?;
        skip(&mut zone, &[':']);
        offset = sign * (hours * 60 + digits(&mut zone, 2)?);
        if !zone.is_empty() {
            return None;
        }
    }
    Some(from_utc(year, month - 1, day, hour, minute) + fine - offset * MINUTE)
}

fn parse_bool(text: &str) -> Option<bool> {
    match text.to_lowercase().as_str() {
        "true" | "1" | "tak" | "yes" | "t" => Some(true),
        "false" | "0" | "nie" | "no" | "f" | "" => Some(false),
        _ => None,
    }
}

/// Says that a value is wrong; the message is in the list of errors.
struct Wrong;

/// One record with its columns by name.
struct Row<'a> {
    header: &'a HashMap<String, usize>,
    fields: &'a [String],
    place: String,
}

impl Row<'_> {
    fn raw(&self, column: &str) -> &str {
        self.header.get(column).and_then(|index| self.fields.get(*index)).map_or("", String::as_str)
    }

    fn get(&self, column: &str) -> &str {
        self.raw(column).trim()
    }

    fn decimal(&self, column: &str, scale: usize, errors: &mut Vec<String>) -> Result<Option<i64>, Wrong> {
        let raw = self.get(column);
        if raw.is_empty() {
            return Ok(None);
        }
        parse_decimal(raw, scale).map(Some).ok_or_else(|| {
            errors.push(format!("{}: niepoprawna liczba w „{column}”: {raw}", self.place));
            Wrong
        })
    }

    fn needed(&self, column: &str, scale: usize, errors: &mut Vec<String>) -> Result<i64, Wrong> {
        self.decimal(column, scale, errors)?.ok_or_else(|| {
            errors.push(format!("{}: brak wartości „{column}”.", self.place));
            Wrong
        })
    }

    fn time(&self, column: &str, errors: &mut Vec<String>) -> Result<Option<i64>, Wrong> {
        let raw = self.get(column);
        if raw.is_empty() {
            return Ok(None);
        }
        parse_iso(raw).map(Some).ok_or_else(|| {
            errors.push(format!("{}: niepoprawna data „{column}”: {raw}", self.place));
            Wrong
        })
    }
}

pub fn parse_csv(input: &str) -> ParsedCsv {
    let mut parsed = ParsedCsv::default();
    let text = input.strip_prefix('\u{feff}').unwrap_or(input);
    if text.trim().is_empty() {
        parsed.errors.push("Plik jest pusty.".into());
        return parsed;
    }
    let first_line = text.lines().next().unwrap_or_default();
    let delimiter = if first_line.matches(';').count() > first_line.matches(',').count() { ';' } else { ',' };
    let records = tokenize(text, delimiter);
    let mut header = HashMap::new();
    for (index, name) in records.first().map(|r| r.fields.as_slice()).unwrap_or_default().iter().enumerate() {
        header.entry(name.trim().to_lowercase()).or_insert(index);
    }
    if !header.contains_key("record") || !header.contains_key("id") {
        parsed.errors.push("To nie jest plik eksportu tej aplikacji (brak kolumn „record” i „id”).".into());
        return parsed;
    }

    let mut format = String::new();
    let mut seen = HashSet::new();
    for Record { fields, line } in &records[1..] {
        let row = Row { header: &header, fields, place: format!("Wiersz {line}") };
        let record = row.get("record").to_lowercase();
        match record.as_str() {
            "meta" => match row.get("key") {
                "format" => format = row.get("value").to_string(),
                "version" => parsed.version = row.get("value").parse().ok(),
                "exported_at" => parsed.exported_at = parse_iso(row.get("value")),
                _ => {}
            },
            "setting" => read_setting(&row, &mut parsed),
            "lpg" | "petrol" => {
                let id = row.get("id").to_string();
                if id.is_empty() {
                    parsed.errors.push(format!("{}: brak identyfikatora.", row.place));
                } else if !seen.insert(id.clone()) {
                    let error = format!("{}: identyfikator {id} występuje w pliku więcej niż raz.", row.place);
                    parsed.errors.push(error);
                } else if record == "lpg" {
                    let fill = read_fill(&row, id, &mut parsed.errors);
                    parsed.fills.extend(fill.ok());
                } else {
                    let purchase = read_petrol(&row, id, &mut parsed.errors);
                    parsed.petrol.extend(purchase.ok());
                }
            }
            _ => parsed.warnings.push(format!("{}: nieznany typ rekordu „{record}” pominięto.", row.place)),
        }
    }

    if format != FORMAT {
        parsed.warnings.push(format!("Brak znacznika formatu {FORMAT}; plik czytam według nagłówków kolumn."));
    }
    if let Some(version) = parsed.version.filter(|version| *version > VERSION) {
        parsed
            .errors
            .push(format!("Plik pochodzi z nowszej wersji aplikacji (format v{version}). Zaktualizuj aplikację."));
    }
    if parsed.fills.is_empty() && parsed.petrol.is_empty() && parsed.settings.is_empty() && parsed.ok() {
        parsed.errors.push("Plik nie zawiera żadnych wpisów ani ustawień.".into());
    }
    parsed
}

/// When it happened, was written down and was changed.
fn read_times(row: &Row, errors: &mut Vec<String>) -> Result<(i64, i64, i64), Wrong> {
    let at = row.time("datetime", errors).and_then(|at| {
        at.ok_or_else(|| {
            errors.push(format!("{}: brak daty „datetime”.", row.place));
            Wrong
        })
    });
    // A wrong time of writing is reported, like everything else in the row.
    let created = row.time("created_at", errors);
    let updated = row.time("updated_at", errors);
    let (at, created, updated) = (at?, created?, updated?);
    let created = created.unwrap_or(at);
    Ok((at, created, updated.unwrap_or(created)))
}

fn read_fill(row: &Row, id: String, errors: &mut Vec<String>) -> Result<LpgFill, Wrong> {
    // Everything is read before the first `?`, so that all the errors of a row are listed.
    let times = read_times(row, errors);
    let cost_gr = row.needed("amount_pln", 2, errors);
    let volume_ml = row.needed("litres", 3, errors);
    let price_milli = row.decimal("price_pln_per_l", 3, errors);
    let trip_m = row.decimal("trip_km", 3, errors);
    let petrol_price_milli = row.needed("petrol_price_pln_per_l", 3, errors);
    let odometer_km = row.decimal("odometer_km", 0, errors);
    let flags = parse_bool(row.get("full_tank")).zip(parse_bool(row.get("restart"))).ok_or_else(|| {
        errors.push(format!("{}: kolumny full_tank/restart przyjmują true/false.", row.place));
        Wrong
    });
    let ((at, created_at, updated_at), (full, restart)) = (times?, flags?);
    let (cost_gr, volume_ml, petrol_price_milli) = (cost_gr?, volume_ml?, petrol_price_milli?);
    let (price_milli, trip_m, odometer_km) = (price_milli?, trip_m?, odometer_km?);
    // 0 l / 0 zł is allowed only for a "start with a full tank" marker.
    if volume_ml == 0 && (cost_gr != 0 || !full) {
        errors.push(format!("{}: liczba litrów musi być większa od zera.", row.place));
        return Err(Wrong);
    }
    if petrol_price_milli == 0 {
        errors.push(format!("{}: cena benzyny musi być większa od zera.", row.place));
        return Err(Wrong);
    }
    Ok(LpgFill {
        id,
        at,
        trip_m,
        volume_ml,
        cost_gr,
        price_milli: price_milli.or_else(|| price_from_cost(cost_gr, volume_ml)).unwrap_or(0),
        petrol_price_milli,
        full,
        restart,
        odometer_km,
        note: row.raw("note").to_string(),
        created_at,
        updated_at,
    })
}

fn read_petrol(row: &Row, id: String, errors: &mut Vec<String>) -> Result<PetrolPurchase, Wrong> {
    let times = read_times(row, errors);
    let cost_gr = row.needed("amount_pln", 2, errors);
    let volume_ml = row.decimal("litres", 3, errors);
    let price_milli = row.decimal("price_pln_per_l", 3, errors);
    let ((at, created_at, updated_at), cost_gr) = (times?, cost_gr?);
    let (volume_ml, price_milli) = (volume_ml?, price_milli?);
    if cost_gr == 0 {
        errors.push(format!("{}: kwota zakupu benzyny musi być większa od zera.", row.place));
        return Err(Wrong);
    }
    Ok(PetrolPurchase {
        id,
        at,
        cost_gr,
        volume_ml: volume_ml.filter(|ml| *ml > 0),
        price_milli: price_milli.filter(|milli| *milli > 0),
        note: row.raw("note").to_string(),
        created_at,
        updated_at,
    })
}

fn read_setting(row: &Row, parsed: &mut ParsedCsv) {
    let (key, value) = (row.get("key"), row.get("value"));
    let s = &mut parsed.settings;
    let errors = &mut parsed.errors;
    let mut decimal = |scale: usize| -> Option<i64> {
        let number = parse_decimal(value, scale);
        if number.is_none() && !value.is_empty() {
            errors.push(format!("{}: niepoprawna wartość ustawienia {key}: {value}", row.place));
        }
        number
    };
    match key {
        "car_name" if value.is_empty() => s.car_name = Some(Settings::default().car_name),
        "car_name" => s.car_name = Some(value.to_string()),
        "install_cost_pln" => s.install_cost_gr = decimal(2),
        "install_date" => s.install_date = Some(parse_iso(value)),
        "ref_consumption_l_per_100km" => s.ref_consumption_ml100 = decimal(3).filter(|ml| *ml > 0),
        "tank_capacity_l" => s.tank_capacity_ml = Some(decimal(3)),
        "tank_fill_pct" => s.tank_fill_pct = value.parse().ok().filter(|pct| (1..=100).contains(pct)),
        "last_lpg_price_pln_per_l" => s.last_lpg_price_milli = Some(decimal(3)),
        "last_petrol_price_pln_per_l" => s.last_petrol_price_milli = Some(decimal(3)),
        "recent_window" => s.recent_window = value.parse().ok().filter(|n| (2..=50).contains(n)),
        "theme" => {
            s.theme = match value {
                "system" => Some(ThemeChoice::System),
                "light" => Some(ThemeChoice::Light),
                "dark" => Some(ThemeChoice::Dark),
                _ => None,
            }
        }
        "dashboard_hidden" => {
            s.dashboard_hidden = Some(value.split('|').filter(|part| !part.is_empty()).map(String::from).collect());
        }
        _ => parsed.warnings.push(format!("{}: nieznane ustawienie „{key}” pominięto.", row.place)),
    }
}

// ---------- import planning ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Replace,
    Merge,
}

/// What an import will do, worked out before anything changes.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportPlan {
    pub mode: ImportMode,
    pub result: Dataset,
    pub added: usize,
    pub identical: usize,
    /// Same id, different content: the copy with the newer updated_at wins.
    pub updated: usize,
    pub kept_existing: usize,
    /// Different id but same date (to the minute), litres and amount: skipped as probable duplicates.
    pub probable_duplicates: usize,
    pub removed: usize,
}

/// What merging needs to know about an entry of either kind.
trait Entry: Clone + PartialEq {
    fn id(&self) -> &str;
    fn times(&mut self) -> (&mut i64, &mut i64);
    /// Two entries with the same signature are probably one, typed on two phones.
    fn signature(&self) -> (i64, Option<i64>, i64);

    /// Whether they say the same, whenever they were written.
    fn same(&self, other: &Self) -> bool {
        let (mut a, mut b) = (self.clone(), other.clone());
        for entry in [&mut a, &mut b] {
            let (created, updated) = entry.times();
            (*created, *updated) = (0, 0);
        }
        a == b
    }

    fn updated_at(&self) -> i64 {
        *self.clone().times().1
    }
}

impl Entry for LpgFill {
    fn id(&self) -> &str {
        &self.id
    }
    fn times(&mut self) -> (&mut i64, &mut i64) {
        (&mut self.created_at, &mut self.updated_at)
    }
    fn signature(&self) -> (i64, Option<i64>, i64) {
        (self.at.div_euclid(MINUTE), Some(self.volume_ml), self.cost_gr)
    }
}

impl Entry for PetrolPurchase {
    fn id(&self) -> &str {
        &self.id
    }
    fn times(&mut self) -> (&mut i64, &mut i64) {
        (&mut self.created_at, &mut self.updated_at)
    }
    fn signature(&self) -> (i64, Option<i64>, i64) {
        (self.at.div_euclid(MINUTE), self.volume_ml, self.cost_gr)
    }
}

fn merge<T: Entry>(entries: &mut Vec<T>, incoming: &[T], plan: &mut ImportPlan) {
    let mut places: HashMap<String, usize> =
        entries.iter().enumerate().map(|(index, entry)| (entry.id().to_string(), index)).collect();
    let mut signatures: HashSet<_> = entries.iter().map(Entry::signature).collect();
    for entry in incoming {
        if let Some(index) = places.get(entry.id()) {
            let current = &mut entries[*index];
            if current.same(entry) {
                plan.identical += 1;
            } else if entry.updated_at() > current.updated_at() {
                *current = entry.clone();
                plan.updated += 1;
            } else {
                plan.kept_existing += 1;
            }
        } else if !signatures.insert(entry.signature()) {
            plan.probable_duplicates += 1;
        } else {
            places.insert(entry.id().to_string(), entries.len());
            entries.push(entry.clone());
            plan.added += 1;
        }
    }
}

pub fn plan_import(existing: &Dataset, parsed: &ParsedCsv, mode: ImportMode) -> ImportPlan {
    let mut settings = match mode {
        ImportMode::Replace => Settings::default(),
        ImportMode::Merge => existing.settings.clone(),
    };
    parsed.settings.apply(&mut settings);
    settings.onboarded = true;
    // Belongs to this phone; never taken from a file.
    settings.backup_dir_uri = existing.settings.backup_dir_uri.clone();

    let mut plan = ImportPlan {
        mode,
        result: Dataset { settings, fills: parsed.fills.clone(), petrol: parsed.petrol.clone() },
        added: 0,
        identical: 0,
        updated: 0,
        kept_existing: 0,
        probable_duplicates: 0,
        removed: 0,
    };
    match mode {
        ImportMode::Replace => {
            plan.added = plan.result.entries();
            plan.removed = existing.entries();
        }
        ImportMode::Merge => {
            let (mut fills, mut petrol) = (existing.fills.clone(), existing.petrol.clone());
            merge(&mut fills, &parsed.fills, &mut plan);
            merge(&mut petrol, &parsed.petrol, &mut plan);
            plan.result.fills = fills;
            plan.result.petrol = petrol;
        }
    }
    plan
}
