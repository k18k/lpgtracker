//! The lock: a face, a finger or the code of the phone opens the app.

use uxide::prelude::*;

use crate::data::store::{Phase, Store};
use crate::domain::time::{MINUTE, now};
use crate::ui::device::Device;
use crate::ui::fields::toggle;
use crate::ui::parts::*;
use crate::ui::theme::*;

/// Whoever is back so soon, as from choosing a file, does not have to unlock again.
const PATIENCE: i64 = MINUTE;
const REASON: &str = "Odblokuj Zwrot LPG";

fn wants_lock(store: Store) -> bool {
    store.peek().data.settings.locks
}

/// Puts the lock over the app when it starts and when it was away. For the root.
pub fn install(store: Store) {
    let locked = signal(false);
    let left_at = signal(None::<i64>);
    effect(move || {
        if store.phase.get() == Phase::Ready && wants_lock(store) {
            locked.set(true);
        }
    });
    effect(move || match app_state() {
        AppState::Background => left_at.set(Some(now())),
        AppState::Active => {
            let away = left_at.get_untracked().is_some_and(|at| now() - at > PATIENCE);
            left_at.set(None);
            if away && wants_lock(store) {
                locked.set(true);
            }
        }
        AppState::Covered => {}
    });
    let unlock = move || {
        spawn(async move {
            // A phone without a code any more cannot ask, and must not keep the data.
            if !Device::knows_owner().await || Device::unlock(REASON).await {
                locked.set(false);
            }
        });
    };
    // Only when it closes: the question itself also takes the app from the front.
    effect(move || {
        if locked.get() {
            unlock();
        }
    });
    cover(locked, move || closed(unlock));
}

fn closed(unlock: impl Fn() + Copy + 'static) -> impl IntoView {
    ux! {
        View {
            grow: 1,
            padding: 24,
            gap: 16,
            justify: Justify::Center,
            background: Color::Background,
            Row { justify: Justify::Center, {icon(shapes::LOCK, 48, LPG_INK)} }
            {Style::Headline.say("Zwrot LPG jest zablokowany").align(Align::Center)}
            {Style::Body
                .say("Użyj twarzy, odcisku palca albo kodu telefonu.")
                .color(MUTED)
                .align(Align::Center)}
            {space(8)}
            {action(Kind::Lpg, "", "Odblokuj", unlock)}
        }
    }
}

/// The switch in the settings.
pub fn switch() -> Row {
    let store = use_store();
    let save = move |locks| store.update_settings(move |settings| settings.locks = locks, || {});
    let change = move |wanted: bool| {
        if !wanted {
            return save(false);
        }
        // Whoever turns it on has to be able to open it.
        spawn(async move {
            if !Device::knows_owner().await {
                store.complain("Najpierw ustaw blokadę ekranu w ustawieniach telefonu.");
            } else if Device::unlock(REASON).await {
                save(true);
            }
        });
    };
    let about = "Otwieranie aplikacji twarzą, odciskiem palca albo kodem telefonu.";
    let switch = Switch::new().checked_with(move || store.settings().locks).on_change(change);
    toggle("Blokada aplikacji", about, switch)
}
