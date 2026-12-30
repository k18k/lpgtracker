//! See src/ui/device.rs.

use uxide::module::Reply;
use uxide::prelude::*;
use uxide::windows::winui::UISettings;

/// Windows Hello, which takes the PIN too.
pub fn knows_owner(reply: Reply<bool>) {
    Biometrics::available().then(move |answer| reply(answer));
}

pub fn unlock(reason: String, reply: Reply<bool>) {
    Biometrics::unlock(reason, "").then(move |answer| reply(answer));
}

pub fn less_motion(reply: Reply<bool>) {
    let moves = UISettings::new().and_then(|settings| settings.AnimationsEnabled());
    reply(!moves.unwrap_or(true));
}
