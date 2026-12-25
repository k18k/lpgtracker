//! The screens and how to get from one to another.

mod dashboard;
mod entry;
mod history;
mod import;
mod lpg;
mod onboarding;
mod petrol;
mod recovery;
mod settings;
mod simulator;
mod stats;
#[cfg(test)]
mod tests;

use uxide::prelude::*;

use crate::data::native::NumberFields;
use crate::data::store::{Phase, Store};
use crate::domain::types::ThemeChoice;
use crate::ui::parts::shapes;
use crate::ui::theme;

/// The first screens, one for each tab.
#[derive(Route, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    #[route("/")]
    Dashboard,
    #[route("/history")]
    History,
    #[route("/stats")]
    Stats,
    #[route("/settings")]
    Settings,
}

const PAGES: [Page; 4] = [Page::Dashboard, Page::History, Page::Stats, Page::Settings];

/// The selected tab, in the context.
#[derive(Clone, Copy)]
pub struct Tabbed(Signal<usize>);

impl Tabbed {
    /// Closes the opened screens and shows `page`.
    pub fn show(self, page: Page) {
        // Uxide closes screens for the address that is under them, which is the
        // selected tab's; the other tab comes after that.
        go(PAGES[self.0.get_untracked()]);
        self.0.set(PAGES.iter().position(|own| *own == page).unwrap_or(0));
    }
}

/// What the form is opened for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    New,
    Fill(String),
    Petrol(String),
}

pub fn open_entry(entry: Entry) {
    push("Wpis", move || entry::entry(entry));
}

pub fn open_fill(id: String) {
    push("Tankowanie", move || lpg::fill_details(id));
}

pub fn open_petrol(id: String) {
    push("Zakup benzyny", move || petrol::petrol_details(id));
}

pub fn open_import() {
    push("Import danych", import::import);
}

pub fn open_simulator() {
    push("Symulator cen", simulator::simulator);
}

/// What the app shows as a whole.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shown {
    Nothing,
    Recovery(String),
    Onboarding,
    Main,
}

#[component]
pub fn App() -> impl IntoView {
    NumberFields::take_commas().or(|| ()).run();
    theme::apply();
    // On iOS, borders keep the shade of the appearance they were made in. The device can
    // change it while the app is away, so the colors are set again on coming back.
    effect(|| {
        if app_active() {
            theme::apply();
        }
    });
    let store = Store::open();
    provide_context(store);
    let tab = signal(0_usize);
    provide_context(Tabbed(tab));
    routes(
        move || PAGES[tab.get().min(3)],
        move |page| tab.set(PAGES.iter().position(|own| *own == page).unwrap_or(0)),
    );
    let look = memo(move || store.settings().theme);
    effect(move || {
        set_theme_mode(match look.get() {
            ThemeChoice::System => Mode::System,
            ThemeChoice::Light => Mode::Light,
            ThemeChoice::Dark => Mode::Dark,
        });
    });
    let shown = memo(move || match store.phase.get() {
        Phase::Loading => Shown::Nothing,
        Phase::Failed(error) => Shown::Recovery(error),
        Phase::Ready if store.settings().onboarded => Shown::Main,
        Phase::Ready => Shown::Onboarding,
    });

    ux! {
        match shown.get() {
            Shown::Nothing => { Stack { hide_header: true, View {} } }
            Shown::Recovery(error) => { Stack { hide_header: true, {recovery::recovery(error)} } }
            Shown::Onboarding => { Stack { hide_header: true, {onboarding::onboarding()} } }
            Shown::Main => {
                Tabs {
                    selected: tab,
                    Tab {
                        title: "Pulpit",
                        icon: shapes::PUMP,
                        Stack { title: "Pulpit", hide_header: true, {dashboard::dashboard()} }
                    }
                    Tab {
                        title: "Historia",
                        icon: icons::LIST,
                        Stack { title: "Historia", hide_header: true, {history::history()} }
                    }
                    Tab {
                        title: "Statystyki",
                        icon: shapes::CHART,
                        Stack { title: "Statystyki", hide_header: true, {stats::stats()} }
                    }
                    Tab {
                        title: "Ustawienia",
                        icon: icons::SETTINGS,
                        Stack { title: "Ustawienia", hide_header: true, {settings::settings()} }
                    }
                }
            }
        }
    }
}
