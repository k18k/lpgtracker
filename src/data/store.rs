//! The state every screen shares. A change goes to the database first; only when it
//! is saved does the screen show it.

use std::rc::Rc;

use serde::Serialize;
use uxide::prelude::*;

use super::db;
use super::files::{back_up, remove_backup};
use crate::domain::csv::ImportPlan;
use crate::domain::forecast::{Basis, Forecast, build_forecast};
use crate::domain::ledger::{Ledger, Totals, build_ledger, compute_totals};
use crate::domain::time::now;
use crate::domain::types::{Dataset, LpgFill, PetrolPurchase, Settings};

/// The data and all that follows from it, at one moment.
pub struct Snapshot {
    /// Different for every change; what makes two snapshots equal or not.
    revision: u64,
    pub data: Dataset,
    pub ledger: Ledger,
    pub totals: Totals,
}

impl PartialEq for Snapshot {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

impl Snapshot {
    fn new(data: Dataset, revision: u64) -> Rc<Self> {
        let ledger = build_ledger(&data);
        let totals = compute_totals(&ledger, &data.settings);
        Rc::new(Snapshot { revision, data, ledger, totals })
    }

    pub fn forecast(&self, basis: Basis) -> Forecast {
        build_forecast(&self.ledger, &self.totals, &self.data.settings, basis)
    }
}

/// Whether the database could be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    Loading,
    Failed(String),
    Ready,
}

/// A short message at the bottom of the screen.
#[derive(Clone)]
pub struct Toast {
    id: u32,
    pub message: String,
    pub error: bool,
    pub undo: Option<Rc<dyn Fn()>>,
}

impl PartialEq for Toast {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BackupStatus {
    pub at: Option<i64>,
    /// Why the copy in the chosen folder could not be written.
    pub folder_error: Option<String>,
}

#[derive(Clone, Copy)]
pub struct Store {
    pub phase: Signal<Phase>,
    snapshot: Signal<Rc<Snapshot>>,
    /// Which intervals the forecast uses.
    pub basis: Signal<Basis>,
    pub toast: Signal<Option<Toast>>,
    toasts: Signal<u32>,
    pub backup: Signal<BackupStatus>,
    /// How many times an import, its undo or clearing replaced everything.
    pub imports: Signal<u32>,
}

/// How long to wait for more changes before writing the backup, in milliseconds.
const BACKUP_DELAY: u32 = 600;

impl Store {
    /// Creates the state and starts reading the database. Call it once, in the root.
    pub fn open() -> Store {
        let store = Store {
            phase: signal(Phase::Loading),
            snapshot: signal(Snapshot::new(Dataset::default(), 0)),
            basis: signal(Basis::All),
            toast: signal(None),
            toasts: signal(0),
            backup: signal(BackupStatus::default()),
            imports: signal(0),
        };
        spawn(async move {
            match db::load().await {
                Ok(data) => batch(|| {
                    store.snapshot.set(Snapshot::new(data, 1));
                    store.phase.set(Phase::Ready);
                }),
                Err(error) => store.phase.set(Phase::Failed(error)),
            }
        });
        store
    }

    /// The current data. Follows changes when read in an effect or a property.
    pub fn get(&self) -> Rc<Snapshot> {
        self.snapshot.get()
    }

    /// The current data, without following it.
    pub fn peek(&self) -> Rc<Snapshot> {
        self.snapshot.get_untracked()
    }

    pub fn settings(&self) -> Settings {
        self.snapshot.with(|now| now.data.settings.clone())
    }

    // --- Messages -------------------------------------------------------

    fn show(&self, message: String, error: bool, undo: Option<Rc<dyn Fn()>>) {
        let (store, id) = (*self, self.toasts.get_untracked() + 1);
        let time = if undo.is_some() { 6000 } else { 3500 };
        self.toasts.set(id);
        self.toast.set(Some(Toast { id, message, error, undo }));
        after(time, move || {
            // A newer message has a timer of its own.
            if store.toasts.get_untracked() == id {
                store.toast.set(None);
            }
        });
    }

    pub fn say(&self, message: impl Into<String>) {
        self.show(message.into(), false, None);
    }

    pub fn complain(&self, message: impl Into<String>) {
        self.show(message.into(), true, None);
    }

    pub fn dismiss_toast(&self) {
        self.toast.set(None);
    }

    // --- Changes --------------------------------------------------------

    /// Saves `steps`, and once that worked shows what is in the database and runs `done`.
    fn commit(&self, steps: Vec<Sql>, done: impl FnOnce() + 'static) {
        let store = *self;
        db::save(steps, move |result| match result {
            Ok(data) => {
                store.snapshot.set(Snapshot::new(data, store.peek().revision + 1));
                store.plan_backup();
                done();
            }
            Err(error) => {
                error_haptic();
                store.complain(format!("Nie zapisano zmian: {error}"));
            }
        });
    }

    fn plan_backup(&self) {
        let (store, revision) = (*self, self.peek().revision);
        after(BACKUP_DELAY, move || {
            if store.peek().revision == revision {
                store.back_up_now();
            }
        });
    }

    pub fn back_up_now(&self) {
        let backup = self.backup;
        back_up(&self.peek().data, move |folder_error| {
            backup.set(BackupStatus { at: Some(now()), folder_error });
        });
    }

    /// Makes `after` of the entry with this id in `table`, and offers to go back to
    /// `before`. None is no entry.
    fn set<T: Serialize + 'static>(
        &self,
        table: &'static str,
        id: &str,
        [before, after]: [Option<T>; 2],
        settings: Option<Settings>,
        message: &'static str,
        done: impl FnOnce() + 'static,
    ) {
        let (store, id) = (*self, id.to_string());
        let step = move |entry: &Option<T>| match entry {
            Some(entry) => db::put(table, entry),
            None => db::delete(table, &id),
        };
        let mut steps = vec![step(&after)];
        steps.extend(settings.iter().flat_map(db::put_settings));
        self.commit(steps, move || {
            let undo = move || store.commit(vec![step(&before)], || {});
            store.show(message.into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    fn fill(&self, id: &str) -> Option<LpgFill> {
        self.peek().ledger.fill(id).cloned()
    }

    fn purchase(&self, id: &str) -> Option<PetrolPurchase> {
        self.peek().data.petrol.iter().find(|p| p.id == id).cloned()
    }

    /// Adds or changes a fill. The newest one also sets the prices suggested next time.
    pub fn save_fill(&self, fill: LpgFill, message: &'static str, done: impl FnOnce() + 'static) {
        let now = self.peek();
        let latest = now.data.fills.iter().all(|f| f.at <= fill.at);
        let settings = latest.then(|| Settings {
            last_lpg_price_milli: Some(fill.price_milli),
            last_petrol_price_milli: Some(fill.petrol_price_milli),
            ..now.data.settings.clone()
        });
        let id = fill.id.clone();
        self.set(db::FILLS, &id, [self.fill(&id), Some(fill)], settings, message, done);
    }

    pub fn delete_fill(&self, id: &str, done: impl FnOnce() + 'static) {
        self.set(db::FILLS, id, [self.fill(id), None], None, "Usunięto tankowanie LPG", done);
    }

    pub fn save_petrol(&self, purchase: PetrolPurchase, message: &'static str, done: impl FnOnce() + 'static) {
        let now = self.peek();
        let latest = now.data.petrol.iter().all(|p| p.at <= purchase.at);
        let settings = purchase
            .price_milli
            .filter(|_| latest)
            .map(|price| Settings { last_petrol_price_milli: Some(price), ..now.data.settings.clone() });
        let id = purchase.id.clone();
        self.set(db::PETROL, &id, [self.purchase(&id), Some(purchase)], settings, message, done);
    }

    pub fn delete_petrol(&self, id: &str, done: impl FnOnce() + 'static) {
        self.set(db::PETROL, id, [self.purchase(id), None], None, "Usunięto zakup benzyny", done);
    }

    pub fn update_settings(&self, change: impl FnOnce(&mut Settings), done: impl FnOnce() + 'static) {
        let mut settings = self.peek().data.settings.clone();
        change(&mut settings);
        self.commit(db::put_settings(&settings), done);
    }

    /// Ends the introduction: the settings and, if the tank is full now, the first entry.
    pub fn finish_onboarding(&self, settings: Settings, start: Option<LpgFill>, done: impl FnOnce() + 'static) {
        let mut steps = db::put_settings(&Settings { onboarded: true, ..settings });
        steps.extend(start.iter().map(|fill| db::put(db::FILLS, fill)));
        self.commit(steps, done);
    }

    pub fn apply_import(&self, plan: ImportPlan, done: impl FnOnce() + 'static) {
        let (store, before) = (*self, self.peek());
        self.commit(db::replace_all(&plan.result), move || {
            let replaced = move || store.imports.update(|count| *count += 1);
            let undo = move || store.commit(db::replace_all(&before.data), replaced);
            replaced();
            store.show("Zaimportowano dane".into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    /// Takes everything off this phone, for a new start. The copy in the folder of the
    /// owner stays.
    pub fn clear(&self) {
        let store = *self;
        db::save(db::clear(), move |result| match result {
            Ok(data) => {
                remove_backup();
                batch(|| {
                    // A backup that is still waiting is of data that is gone.
                    store.snapshot.set(Snapshot::new(data, store.peek().revision + 1));
                    store.backup.set(BackupStatus::default());
                    store.dismiss_toast();
                });
            }
            Err(error) => store.complain(format!("Nie usunięto danych: {error}")),
        });
    }
}

/// Uxide has one kind of haptic tap; two of them feel like a warning.
fn error_haptic() {
    haptic();
    after(120, haptic);
}
