//! "Totem" palette: the dashboard is a dark station price pylon standing on
//! concrete (day) or asphalt (night). Colors carry meaning only:
//! LPG = amber, petrol = teal, gain = green, loss = red.

use uxide::prelude::*;

pub const MUTED: Color = Color::SecondaryText;
/// Amber dark enough to be read on a light surface.
pub const LPG_INK: Color = Color::Accent;
pub const GAIN: Color = Color::Success;
pub const LOSS: Color = Color::Danger;
pub const HAIRLINE: Color = Color::Separator;
pub const SURFACE_ALT: Color = Color::Custom("surface-alt");
pub const LPG: Color = Color::Custom("lpg");
pub const ON_LPG: Color = Color::Custom("on-lpg");
pub const LPG_SOFT: Color = Color::Custom("lpg-soft");
pub const LOSS_SOFT: Color = Color::Custom("loss-soft");
pub const PETROL: Color = Color::Custom("petrol");
pub const ON_PETROL: Color = Color::Custom("on-petrol");

pub const PYLON: Color = Color::Custom("pylon");
pub const PANEL: Color = Color::Custom("panel");
pub const SEAM: Color = Color::Custom("seam");
pub const ON_PYLON: Color = Color::Custom("on-pylon");
pub const ON_PYLON_MUTED: Color = Color::Custom("on-pylon-muted");
pub const PETROL_ON_PYLON: Color = Color::Custom("petrol-on-pylon");
pub const GAIN_ON_PYLON: Color = Color::Custom("gain-on-pylon");
pub const LOSS_ON_PYLON: Color = Color::Custom("loss-on-pylon");

/// This pair stays apart for color-blind people, on both surfaces.
pub const CHART_LPG: Color = Color::Custom("chart-lpg");
pub const CHART_PETROL: Color = Color::Custom("chart-petrol");

/// Every color: its name, then its light and its dark value.
const PALETTE: [(Color, u32, u32); 27] = [
    (Color::Text, 0x0E1726, 0xEDF1F6),
    (MUTED, 0x4D5A6C, 0x9CA9BB),
    (Color::Background, 0xE4E8EE, 0x06090F),
    (Color::Surface, 0xF7F8FA, 0x0E151F),
    (LPG_INK, 0x7A5900, 0xF5B700),
    (Color::OnAccent, 0xF7F8FA, 0x1A1300),
    (GAIN, 0x1F7A3A, 0x4CC56B),
    (LOSS, 0xC42B30, 0xFF6B6F),
    (HAIRLINE, 0xC3CAD5, 0x25324A),
    (SURFACE_ALT, 0xD9DEE6, 0x172131),
    (LPG, 0xF5B700, 0xF5B700),
    (ON_LPG, 0x1A1300, 0x1A1300),
    (LPG_SOFT, 0xFCEBB8, 0x3A2D05),
    (LOSS_SOFT, 0xF8D7D8, 0x3D1517),
    (PETROL, 0x00809A, 0x3CB6CF),
    (ON_PETROL, 0x04222A, 0x04222A),
    (PYLON, 0x0E1726, 0x0F1A2B),
    (PANEL, 0x16233A, 0x17253D),
    (SEAM, 0x23324C, 0x26375A),
    (ON_PYLON, 0xF4F6F8, 0xF4F6F8),
    (ON_PYLON_MUTED, 0xA3B0C2, 0xA3B0C2),
    (PETROL_ON_PYLON, 0x3CB6CF, 0x3CB6CF),
    (GAIN_ON_PYLON, 0x4CC56B, 0x4CC56B),
    (LOSS_ON_PYLON, 0xFF6B6F, 0xFF6B6F),
    (CHART_LPG, 0xB07D00, 0xC08A00),
    (CHART_PETROL, 0x00809A, 0x1D9BB5),
    (Color::Warning, 0x7A5900, 0xF5B700),
];

pub fn apply() {
    let theme = PALETTE.iter().fold(Theme::new(), |theme, (role, light, dark)| theme.color(*role, *light, *dark));
    set_theme(theme.font("Barlow"));
}

/// The light and the dark value of a color, for what is drawn natively.
pub fn shades(color: Color) -> [u32; 2] {
    PALETTE.iter().find(|(role, ..)| *role == color).map_or([0x80_80_80; 2], |(_, light, dark)| [*light, *dark])
}

/// The text styles. Figures use the condensed face, everything else Barlow.
#[derive(Debug, Clone, Copy)]
pub enum Style {
    Display,
    FigureM,
    FigureS,
    Headline,
    Title,
    Body,
    Strong,
    Label,
    Caption,
}

impl Style {
    /// A text in this style, without its content.
    pub fn text(self) -> Text {
        let (size, line, weight, figure) = match self {
            Style::Display => (44, 48, Weight::Bold, true),
            Style::FigureM => (24, 28, Weight::Semibold, true),
            Style::FigureS => (19, 22, Weight::Semibold, true),
            Style::Headline => (24, 30, Weight::Semibold, false),
            Style::Title => (19, 24, Weight::Semibold, false),
            Style::Body => (16, 22, Weight::Regular, false),
            Style::Strong => (16, 22, Weight::Medium, false),
            Style::Label => (14, 18, Weight::Medium, false),
            Style::Caption => (13, 17, Weight::Regular, false),
        };
        let text = Text::new().font_size(size).line_height(line).weight(weight).color(Color::Text);
        if figure { text.font("Barlow Condensed") } else { text }
    }

    pub fn say(self, content: impl Into<String>) -> Text {
        self.text().text(content)
    }
}
