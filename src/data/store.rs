//! The state every screen shares. A change goes to the database first; only when it
//! is saved does the screen show it.

use std::rc::Rc;

use uxide::prelude::*;

use super::db;
use super::files::back_up;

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
    /// How many times an import, or its undo, replaced everything.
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

    /// Saves `steps`, and once that worked shows `next` and runs `done`.
    fn commit(&self, steps: Vec<Sql>, next: Dataset, done: impl FnOnce() + 'static) {
        let store = *self;
        db::write(steps, move |result| match result {
            Ok(()) => {
                store.snapshot.set(Snapshot::new(next, store.peek().revision + 1));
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

    /// Replaces the entry with this id by `fill`, or removes it.
    fn set_fill(&self, id: &str, fill: Option<LpgFill>, settings: Option<Settings>, done: impl FnOnce() + 'static) {
        let mut next = self.peek().data.clone();
        next.fills.retain(|f| f.id != id);
        let mut steps = vec![fill.as_ref().map_or_else(|| db::delete_fill(id), db::put_fill)];
        next.fills.extend(fill);
        if let Some(settings) = settings {
            steps.extend(db::put_settings(&settings));
            next.settings = settings;
        }
        self.commit(steps, next, done);
    }

    fn set_petrol(
        &self,
        id: &str,
        purchase: Option<PetrolPurchase>,
        settings: Option<Settings>,
        done: impl FnOnce() + 'static,
    ) {
        let mut next = self.peek().data.clone();
        next.petrol.retain(|p| p.id != id);
        let mut steps = vec![purchase.as_ref().map_or_else(|| db::delete_petrol(id), db::put_petrol)];
        next.petrol.extend(purchase);
        if let Some(settings) = settings {
            steps.extend(db::put_settings(&settings));
            next.settings = settings;
        }
        self.commit(steps, next, done);
    }

    /// Adds or changes a fill. The newest one also sets the prices suggested next time.
    pub fn save_fill(&self, fill: LpgFill, message: &'static str, done: impl FnOnce() + 'static) {
        let now = self.peek();
        let before = now.data.fills.iter().find(|f| f.id == fill.id).cloned();
        let latest = now.data.fills.iter().all(|f| f.at <= fill.at);
        let settings = latest.then(|| Settings {
            last_lpg_price_milli: Some(fill.price_milli),
            last_petrol_price_milli: Some(fill.petrol_price_milli),
            ..now.data.settings.clone()
        });
        let (store, id) = (*self, fill.id.clone());
        self.set_fill(&id.clone(), Some(fill), settings, move || {
            let undo = move || store.set_fill(&id, before.clone(), None, || {});
            store.show(message.into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    pub fn delete_fill(&self, id: &str, done: impl FnOnce() + 'static) {
        let Some(removed) = self.peek().ledger.fill(id).cloned() else { return };
        let (store, id) = (*self, id.to_string());
        self.set_fill(&id.clone(), None, None, move || {
            let undo = move || store.set_fill(&id, Some(removed.clone()), None, || {});
            store.show("Usunięto tankowanie LPG".into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    pub fn save_petrol(&self, purchase: PetrolPurchase, message: &'static str, done: impl FnOnce() + 'static) {
        let now = self.peek();
        let before = now.data.petrol.iter().find(|p| p.id == purchase.id).cloned();
        let latest = now.data.petrol.iter().all(|p| p.at <= purchase.at);
        let settings = purchase
            .price_milli
            .filter(|_| latest)
            .map(|price| Settings { last_petrol_price_milli: Some(price), ..now.data.settings.clone() });
        let (store, id) = (*self, purchase.id.clone());
        self.set_petrol(&id.clone(), Some(purchase), settings, move || {
            let undo = move || store.set_petrol(&id, before.clone(), None, || {});
            store.show(message.into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    pub fn delete_petrol(&self, id: &str, done: impl FnOnce() + 'static) {
        let Some(removed) = self.peek().data.petrol.iter().find(|p| p.id == id).cloned() else { return };
        let (store, id) = (*self, id.to_string());
        self.set_petrol(&id.clone(), None, None, move || {
            let undo = move || store.set_petrol(&id, Some(removed.clone()), None, || {});
            store.show("Usunięto zakup benzyny".into(), false, Some(Rc::new(undo)));
            done();
        });
    }

    pub fn update_settings(&self, change: impl FnOnce(&mut Settings), done: impl FnOnce() + 'static) {
        let mut next = self.peek().data.clone();
        change(&mut next.settings);
        self.commit(db::put_settings(&next.settings), next, done);
    }

    /// Ends the introduction: the settings and, if the tank is full now, the first entry.
    pub fn finish_onboarding(&self, settings: Settings, start: Option<LpgFill>, done: impl FnOnce() + 'static) {
        let mut next = self.peek().data.clone();
        next.settings = Settings { onboarded: true, ..settings };
        let mut steps = db::put_settings(&next.settings);
        steps.extend(start.as_ref().map(db::put_fill));
        next.fills.extend(start);
        self.commit(steps, next, done);
    }

    pub fn apply_import(&self, plan: ImportPlan, done: impl FnOnce() + 'static) {
        let (store, before) = (*self, self.peek());
        self.commit(db::replace_all(&plan.result), plan.result, move || {
            let replaced = move || store.imports.update(|count| *count += 1);
            let undo = move || store.commit(db::replace_all(&before.data), before.data.clone(), replaced);
            replaced();
            store.show("Zaimportowano dane".into(), false, Some(Rc::new(undo)));
            done();
        });
    }
}

/// Uxide has one kind of haptic tap; two of them feel like a warning.
fn error_haptic() {
    haptic();
    after(120, haptic);
}
