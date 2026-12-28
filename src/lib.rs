//! Zwrot LPG: what an LPG installation really saves, and when it pays for itself.

mod data;
mod domain;
mod screens;
mod ui;

#[uxide::main]
fn main() {
    uxide::launch(screens::App);
}
