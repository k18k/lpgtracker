//! Shown when the database cannot be read. It needs nothing but the file system, so
//! the owner can still take the data out.

use uxide::prelude::*;

use crate::data::files::{Stored, share_stored};
use crate::ui::parts::{Kind, action, scroll, stretch};
use crate::ui::theme::*;

pub fn recovery(error: String) -> impl IntoView {
    let message = signal(String::new());
    let share = move |stored: Stored| {
        move || {
            share_stored(stored, move |result| {
                message.set(match result {
                    Ok(true) => String::new(),
                    Ok(false) => "Tego pliku jeszcze nie ma na urządzeniu.".into(),
                    Err(error) => error,
                });
            });
        }
    };
    scroll(
        0,
        ux! {
            View {
                gap: 16,
                {Style::Headline.say("Coś się zepsuło, ale dane są bezpieczne")}
                {Style::Body.say(
                    "Historia tankowań leży w zwykłej, nieszyfrowanej bazie SQLite, a po każdej zmianie aplikacja zapisuje też czytelną kopię CSV. Możesz je teraz wysłać do siebie (mail, dysk), otworzyć w arkuszu albo dać do odczytania asystentowi AI.",
                )}
                {action(Kind::Lpg, icons::SHARE, "Udostępnij kopię CSV", share(Stored::Backup))}
                {action(Kind::Tonal, icons::SHARE, "Udostępnij plik bazy SQLite", share(Stored::Database))}
                {Style::Label.text().color(LOSS).text_with(move || message.get())}
                Row {
                    padding: 12,
                    corner_radius: 8,
                    background: SURFACE_ALT,
                    {Style::Caption.say(error).color(MUTED).grow(1)}
                }
                {stretch()}
            }
        },
    )
}
