//! What the phone can do and Uxide does not offer: ios/Device.swift,
//! android/pl/zwrotlpg/app/Device.kt and windows/device.rs.

use uxide::prelude::*;

#[native_module(ios, android = "pl.zwrotlpg.app.Device", windows)]
pub trait Device {
    /// Whether the phone can tell its owner: by a face, a finger or its code.
    fn knows_owner() -> bool;
    /// Asks for the face, the finger or the code.
    fn unlock(reason: String) -> bool;
    /// Whether the owner asked the system for less motion.
    fn less_motion() -> bool;
}

/// How long a needle or a bar takes to its place, in milliseconds.
const GLIDE: f64 = 900.0;

/// Follows `target`, which it reaches gently, from 0 at first.
pub fn glide(target: impl Fn() -> f64 + 'static) -> Signal<f64> {
    let shown = signal(0.0);
    let round = signal(0_u32);
    let target = memo(target);
    effect(move || {
        let goal = target.get();
        let own = round.get_untracked() + 1;
        round.set(own);
        spawn(async move {
            let from = shown.get_untracked();
            if from == goal || Device::less_motion().await {
                return shown.set(goal);
            }
            let start = next_frame().await;
            // A newer target has a round of its own.
            while round.get_untracked() == own {
                let passed = ((next_frame().await - start) / GLIDE).min(1.0);
                shown.set(from + (goal - from) * (1.0 - (1.0 - passed).powi(3)));
                if passed >= 1.0 {
                    return;
                }
            }
        });
    });
    shown
}
