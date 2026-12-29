//! What people and the stores want to know about the app: privacy and licences.

use uxide::prelude::*;

use crate::ui::parts::*;
use crate::ui::theme::*;

/// Where the privacy policy of the stores is, and where problems are reported.
pub const PRIVACY_URL: &str = "https://github.com/k18k/lpgtracker/blob/main/docs/PRIVACY.md";
pub const ISSUES_URL: &str = "https://github.com/k18k/lpgtracker/issues";

/// Made by `scripts/licenses.py`.
const LICENSES: &str = include_str!("../../assets/licenses.txt");

pub fn privacy() -> impl IntoView {
    const POINTS: [(&str, &str); 4] = [
        (
            "Dane zostają u Ciebie",
            "Tankowania, zakupy i ustawienia są zapisane tylko w tym telefonie. Aplikacja nie ma kont, reklam ani analityki i nie wysyła niczego do autora.",
        ),
        (
            "Kopie i eksport",
            "Plik CSV albo PDF trafia tylko tam, gdzie go zapiszesz lub udostępnisz. Folder automatycznej kopii wybierasz w ustawieniach.",
        ),
        (
            "Kopia systemowa",
            "Telefon może dołączyć dane aplikacji do swojej kopii zapasowej (Google albo iCloud). Włączasz to i wyłączasz w ustawieniach telefonu.",
        ),
        (
            "Blokada",
            "Twarz, odcisk palca i kod sprawdza system telefonu. Aplikacja dostaje tylko odpowiedź: tak lub nie.",
        ),
    ];
    let points = POINTS.iter().fold(View::new().gap(20), |list, (title, text)| {
        list.child(View::new().gap(4).child(Style::Strong.say(*title)).child(Style::Body.say(*text).color(MUTED)))
    });
    let policy = action(Kind::Tonal, "", "Pełna polityka prywatności", || open_url(PRIVACY_URL));
    page(
        View::new()
            .child(top_bar("Wstecz", "Prywatność", "", || {}))
            .child(scroll(32, vec![points.into_view(), policy.into_view()])),
        false,
    )
}

pub fn licenses() -> impl IntoView {
    let texts = LICENSES.split("\n\n").fold(View::new().gap(12), |list, part| list.child(Style::Caption.say(part)));
    page(View::new().child(top_bar("Wstecz", "Licencje", "", || {})).child(scroll(32, texts)), false)
}
