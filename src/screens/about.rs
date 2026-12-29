//! What people and the stores want to know about the app: privacy and licences.

use uxide::prelude::*;

use crate::ui::parts::*;
use crate::ui::theme::*;

/// Where problems are reported.
pub const ISSUES_URL: &str = "https://github.com/k18k/lpgtracker/issues";

/// Made by `scripts/licenses.py`.
const LICENSES: &str = include_str!("../../assets/licenses.txt");

pub fn privacy() -> impl IntoView {
    let points = [
        (t!("privacy.stays"), t!("privacy.stays_about")),
        (t!("privacy.copies"), t!("privacy.copies_about")),
        (t!("privacy.system"), t!("privacy.system_about")),
        (t!("privacy.lock"), t!("privacy.lock_about")),
    ];
    let points = points.into_iter().fold(View::new().gap(20), |list, (title, text)| {
        list.child(View::new().gap(4).child(Style::Strong.say(title)).child(Style::Body.say(text).color(MUTED)))
    });
    let policy = action(Kind::Tonal, "", t!("privacy.policy"), || open_url(&t!("privacy.policy_url")));
    page(
        View::new()
            .child(top_bar(t!("common.back"), t!("nav.privacy"), "", || {}))
            .child(scroll(32, vec![points.into_view(), policy.into_view()])),
        false,
    )
}

pub fn licenses() -> impl IntoView {
    let texts = LICENSES.split("\n\n").fold(View::new().gap(12), |list, part| list.child(Style::Caption.say(part)));
    page(View::new().child(top_bar(t!("common.back"), t!("nav.licenses"), "", || {})).child(scroll(32, texts)), false)
}
