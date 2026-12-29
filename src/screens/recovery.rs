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
            message.set(match share_stored(stored) {
                Ok(true) => String::new(),
                Ok(false) => t!("recovery.no_file"),
                Err(error) => error.to_string(),
            });
        }
    };
    scroll(
        0,
        ux! {
            View {
                gap: 16,
                {Style::Headline.say(t!("recovery.title"))}
                {Style::Body.say(
                    t!("recovery.about"),
                )}
                {action(Kind::Lpg, icons::SHARE, t!("recovery.share_csv"), share(Stored::Backup))}
                {action(Kind::Tonal, icons::SHARE, t!("recovery.share_database"), share(Stored::Database))}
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
