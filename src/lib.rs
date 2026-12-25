//! Zwrot LPG: what an LPG installation really saves, and when it pays for itself.

// `ux!` puts the conditions of `if` and `match` into closures of its own.
#![allow(clippy::redundant_closure)]

mod data;
mod domain;
mod screens;
mod ui;

#[uxide::main]
fn main() {
    uxide::launch(screens::App);
}
