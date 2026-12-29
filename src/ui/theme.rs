//! British racing green with racing yellow, like the car this app was made for. Colors
//! carry meaning: LPG = yellow, petrol = blue, gain = green, loss = red.

use uxide::prelude::*;

pub const MUTED: Color = Color::SecondaryText;
/// Names and marks of LPG on a plain surface: yellow could not be read on a light one.
pub const LPG_INK: Color = Color::Accent;
pub const GAIN: Color = Color::Success;
pub const LOSS: Color = Color::Danger;
pub const HAIRLINE: Color = Color::Separator;
pub const SURFACE_ALT: Color = Color::Custom("surface-alt");
/// What people write in, on a card and on the plain screen.
pub const FIELD: Color = Color::Custom("field");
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
const PALETTE: [(Color, u32, u32); 28] = [
    (Color::Text, 0x0C2119, 0xF1F4EC),
    (MUTED, 0x52645B, 0x9DB3A8),
    (Color::Background, 0xEBEFE8, 0x06120D),
    (Color::Surface, 0xFBFCF9, 0x0D1E17),
    (LPG_INK, 0x0B5F41, 0xFFDD1F),
    (Color::OnAccent, 0xFBFCF9, 0x10261C),
    (GAIN, 0x14793F, 0x5FD68B),
    (LOSS, 0xC0322A, 0xFF7F70),
    (HAIRLINE, 0xCBD5CC, 0x21382E),
    (SURFACE_ALT, 0xDCE4DB, 0x182D24),
    (FIELD, 0xE3EAE2, 0x152920),
    (LPG, 0xFFDD1F, 0xFFDD1F),
    (ON_LPG, 0x10261C, 0x10261C),
    (LPG_SOFT, 0xFFF1A6, 0x38340D),
    (LOSS_SOFT, 0xF9DAD6, 0x431B17),
    (PETROL, 0x2B6CB0, 0x7DB5F0),
    (ON_PETROL, 0x071B30, 0x071B30),
    (PYLON, 0x0A3A2A, 0x0A2F22),
    (PANEL, 0x0F4935, 0x0F3E2D),
    (SEAM, 0x236A50, 0x1F5B45),
    (ON_PYLON, 0xF7F5E9, 0xF7F5E9),
    (ON_PYLON_MUTED, 0xACCABB, 0xACCABB),
    (PETROL_ON_PYLON, 0x92C5FA, 0x92C5FA),
    (GAIN_ON_PYLON, 0x86E5AA, 0x86E5AA),
    (LOSS_ON_PYLON, 0xFF9C8F, 0xFF9C8F),
    (CHART_LPG, 0xA88200, 0xD9BB1C),
    (CHART_PETROL, 0x2B6CB0, 0x6FA8E6),
    (Color::Warning, 0x7A5F00, 0xFFDD1F),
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
