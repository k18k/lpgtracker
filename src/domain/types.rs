//! Storage units (all integers, so sums never drift):
//! - money: grosze (1/100 zł)
//! - unit prices: "milli" = 1/1000 zł per litre (3,49 zł/l -> 3490)
//! - volume: millilitres
//! - distance: metres
//! - reference consumption: millilitres per 100 km (8,3 l/100 km -> 8300)
//! - timestamps: epoch milliseconds

use serde::{Deserialize, Serialize};

/// The fields of an entry are the columns of its table, under the same names and in the
/// same order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LpgFill {
    pub id: String,
    pub at: i64,
    /// Trip distance since the previous LPG entry (any kind). None when unknown.
    pub trip_m: Option<i64>,
    pub volume_ml: i64,
    pub cost_gr: i64,
    pub price_milli: i64,
    /// Petrol price at the time of this fill, used for the hypothetical petrol cost.
    pub petrol_price_milli: i64,
    /// Tank filled to the brim (full-to-full method).
    pub full: bool,
    /// Measurement restarts here: the interval that would end on this entry is not
    /// trusted (missed entry, trip meter not reset, first fill after a break).
    pub restart: bool,
    pub odometer_km: Option<i64>,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl LpgFill {
    /// "Start with a full tank": says that the tank is full, without a purchase.
    pub fn is_marker(&self) -> bool {
        self.volume_ml == 0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PetrolPurchase {
    pub id: String,
    pub at: i64,
    pub cost_gr: i64,
    pub volume_ml: Option<i64>,
    pub price_milli: Option<i64>,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Every field is one row of the `settings` table, under its name here.
/// Do not rename them: databases on phones use these names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub car_name: String,
    pub install_cost_gr: i64,
    pub install_date: Option<i64>,
    pub ref_consumption_ml100: i64,
    pub tank_capacity_ml: Option<i64>,
    /// Usable share of the tank, percent (LPG tanks are filled to ~80%).
    pub tank_fill_pct: i64,
    pub last_lpg_price_milli: Option<i64>,
    pub last_petrol_price_milli: Option<i64>,
    pub onboarded: bool,
    pub theme: ThemeChoice,
    /// Number of recent closed intervals used for the "recent" forecast.
    pub recent_window: i64,
    /// The folder that receives the automatic CSV backup, as the platform names it.
    pub backup_dir_uri: Option<String>,
    /// Whether the app asks for a face, a finger or the code of the phone.
    pub locks: bool,
    pub dashboard_hidden: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            car_name: String::new(),
            install_cost_gr: 0,
            install_date: None,
            ref_consumption_ml100: 0,
            tank_capacity_ml: None,
            tank_fill_pct: 80,
            last_lpg_price_milli: None,
            last_petrol_price_milli: None,
            onboarded: false,
            theme: ThemeChoice::System,
            recent_window: 5,
            backup_dir_uri: None,
            locks: false,
            dashboard_hidden: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dataset {
    pub settings: Settings,
    pub fills: Vec<LpgFill>,
    pub petrol: Vec<PetrolPurchase>,
}

impl Dataset {
    pub fn entries(&self) -> usize {
        self.fills.len() + self.petrol.len()
    }
}
