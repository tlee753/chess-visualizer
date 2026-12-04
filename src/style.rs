//! Look and feel, matching tlee753.com (Bootstrap 6 tokens from its site.sass).

use std::sync::LazyLock;

use iced::border::{Border, Radius};
use iced::font::Family;
use iced::theme::Palette;
use iced::widget::{button, container, radio};
use iced::gradient::{Gradient, Linear};
use iced::{Background, Color, Degrees, Font, Theme, color};

pub const LEXEND: Font = Font {
    family: Family::Name("Lexend"),
    ..Font::DEFAULT
};
pub const LEXEND_BYTES: &[u8] = include_bytes!("lexend.ttf");

/// --bs-radius-5 / --bs-radius-7 at 16px per rem.
pub const RADIUS: f32 = 8.0;
pub const RADIUS_LARGE: f32 = 12.0;

/// Rounding of each square.
pub const SQUARE_RADIUS: f32 = 4.0;
/// Gap between squares.
pub const SQUARE_GAP: f32 = 2.0;

pub static LIGHT: LazyLock<Theme> = LazyLock::new(|| {
    Theme::custom(
        "tlee753 Light",
        Palette {
            background: Color::WHITE,
            text: color!(0x171a1d),    // gray-900
            primary: color!(0x0277bd), // $brand-light
            success: color!(0x00b15a), // green-500
            warning: color!(0xfffc66),
            danger: color!(0xe62845), // red-500
        },
    )
});

pub static DARK: LazyLock<Theme> = LazyLock::new(|| {
    Theme::custom(
        "tlee753 Dark",
        Palette {
            background: Color::BLACK,
            text: color!(0xf1f2f3),    // gray-050
            primary: color!(0x00ffaf), // $brand-dark
            success: color!(0x00b15a),
            warning: color!(0xfffc66),
            danger: color!(0xe62845),
        },
    )
});

/// Surface and border tokens that the generated palette doesn't match.
struct Tokens {
    surface: Color, // --bs-bg-1
    inset: Color,   // --bs-bg-2
    border: Color,  // --bs-border-color
    muted: Color,   // --bs-fg-3
}

fn tokens(theme: &Theme) -> Tokens {
    if theme.extended_palette().is_dark {
        Tokens {
            surface: color!(0x0f1214), // gray-950
            inset: color!(0x171a1d),   // gray-900
            border: color!(0x444b51),  // gray-700
            muted: color!(0x77828c),   // gray-500
        }
    } else {
        Tokens {
            surface: color!(0xf6f7f8), // gray-025
            inset: color!(0xf1f2f3),   // gray-050
            border: color!(0xc6cbcf),  // gray-200
            muted: color!(0x5d666e),   // gray-600
        }
    }
}

fn rounded(radius: f32, color: Color) -> Border {
    Border {
        color,
        width: 1.0,
        radius: radius.into(),
    }
}

/// Top bar.
pub fn toolbar(theme: &Theme) -> container::Style {
    let t = tokens(theme);
    container::Style {
        background: Some(t.surface.into()),
        border: rounded(RADIUS_LARGE, t.border),
        ..Default::default()
    }
}

/// Notepad and other inset panels.
pub fn panel(theme: &Theme) -> container::Style {
    let t = tokens(theme);
    container::Style {
        background: Some(t.inset.into()),
        border: rounded(RADIUS, t.border),
        ..Default::default()
    }
}

/// Dialog card.
pub fn card(theme: &Theme) -> container::Style {
    let t = tokens(theme);
    container::Style {
        background: Some(theme.palette().background.into()),
        border: rounded(RADIUS_LARGE, t.border),
        shadow: iced::Shadow {
            color: Color { a: 0.4, ..Color::BLACK },
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 32.0,
        },
        ..Default::default()
    }
}

/// Backdrop behind a dialog.
pub fn backdrop(theme: &Theme) -> container::Style {
    let base = theme.palette().background;
    container::background(Color { a: 0.7, ..base })
}

/// The gaps between squares show the page background through.
pub fn board_frame(_theme: &Theme) -> container::Style {
    container::Style::default()
}

pub fn square(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: Radius::from(SQUARE_RADIUS),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Black or white, whichever reads better on `fill`.
pub fn ink_on(fill: Color) -> Color {
    let luma = 0.2126 * fill.r + 0.7152 * fill.g + 0.0722 * fill.b;
    if luma > 0.45 { Color::BLACK } else { Color::WHITE }
}

/// Filled brand-coloured button.
pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        border: Border {
            radius: RADIUS.into(),
            ..Default::default()
        },
        ..button::primary(theme, status)
    }
}

/// Tints an icon inside a primary button to the button's text colour.
pub fn button_icon(theme: &Theme, _status: iced::widget::svg::Status) -> iced::widget::svg::Style {
    iced::widget::svg::Style {
        color: Some(theme.extended_palette().primary.base.text),
    }
}

/// Borderless button that looks like a link / menu item.
pub fn link_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();
    let t = tokens(theme);
    let (background, text_color) = match status {
        button::Status::Hovered | button::Status::Pressed => {
            (Some(t.inset.into()), palette.primary.base.color)
        }
        button::Status::Disabled => (None, t.muted),
        button::Status::Active => (None, palette.background.base.text),
    };
    button::Style {
        background,
        text_color,
        border: Border {
            radius: RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// A row in the game list; the open game uses the theme's brand colour.
pub fn list_item(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    if selected {
        primary_button(theme, status)
    } else {
        link_button(theme, status)
    }
}

/// Heat map colours. Each ramp runs from weakest to strongest; the first
/// tension shade doubles as the combined map's tension colour.
#[derive(Debug)]
pub struct HeatColors {
    pub white: [Color; 4],
    pub black: [Color; 4],
    pub tension: [Color; 4],
}

/// Green for white, red for black.
pub static CLASSIC: HeatColors = HeatColors {
    white: [
        Color::from_rgb8(0x7a, 0xeb, 0x6a),
        Color::from_rgb8(0x61, 0xd8, 0x36),
        Color::from_rgb8(0x1d, 0xb1, 0x00),
        Color::from_rgb8(0x01, 0x71, 0x00),
    ],
    black: [
        Color::from_rgb8(0xff, 0x96, 0x8d),
        Color::from_rgb8(0xff, 0x64, 0x4e),
        Color::from_rgb8(0xee, 0x22, 0x0c),
        Color::from_rgb8(0xb5, 0x17, 0x00),
    ],
    tension: [
        Color::from_rgb8(0xff, 0xfc, 0x66),
        Color::from_rgb8(0xf5, 0xdc, 0x2a),
        Color::from_rgb8(0xd9, 0xb3, 0x00),
        Color::from_rgb8(0xa6, 0x85, 0x00),
    ],
};

/// Colour-blind friendly: cyan for white, neon magenta for black, neon green
/// for tension. Tuned so the two sides stay apart under simulated protanopia
/// and deuteranopia, where green and red run together.
pub static NEON: HeatColors = HeatColors {
    white: [
        Color::from_rgb8(0x7d, 0xfa, 0xff),
        Color::from_rgb8(0x00, 0xe8, 0xff),
        Color::from_rgb8(0x00, 0xb4, 0xe8),
        Color::from_rgb8(0x00, 0x6a, 0xa8),
    ],
    black: [
        Color::from_rgb8(0xeb, 0x99, 0xff),
        Color::from_rgb8(0xd6, 0x00, 0xff),
        Color::from_rgb8(0xa3, 0x00, 0xc8),
        Color::from_rgb8(0x6a, 0x00, 0x85),
    ],
    tension: [
        Color::from_rgb8(0x00, 0xff, 0x9f),
        Color::from_rgb8(0x00, 0xd9, 0x86),
        Color::from_rgb8(0x00, 0xb0, 0x6d),
        Color::from_rgb8(0x00, 0x80, 0x52),
    ],
};

/// How a heat map choice block is painted.
#[derive(Debug, Clone, Copy)]
pub enum Swatch {
    /// Matches the other panels.
    Plain,
    /// Painted white with black text.
    White,
    /// Painted black with white text.
    Black,
    /// White's colour fading into black's, with black text.
    Both(&'static HeatColors),
    /// The tension colour with black text.
    Tension(&'static HeatColors),
}

impl Swatch {
    /// (fill, ink) for the painted swatches.
    fn colors(self) -> Option<(Background, Color)> {
        match self {
            Swatch::Plain => None,
            Swatch::White => Some((Color::WHITE.into(), Color::BLACK)),
            Swatch::Black => Some((Color::BLACK.into(), Color::WHITE)),
            Swatch::Both(heat) => {
                let fade = Linear::new(Degrees(90.0))
                    .add_stop(0.0, heat.white[0])
                    .add_stop(1.0, heat.black[0]);
                Some((Gradient::Linear(fade).into(), Color::BLACK))
            }
            Swatch::Tension(heat) => Some((heat.tension[0].into(), Color::BLACK)),
        }
    }
}

/// Block around a heat map choice. Painted blocks are outlined in the theme's
/// text colour, so the white block shows on the light theme and the black
/// block on the dark one.
pub fn side_block(swatch: Swatch) -> impl Fn(&Theme) -> container::Style {
    move |theme| match swatch.colors() {
        None => panel(theme),
        Some((fill, ink)) => container::Style {
            background: Some(fill),
            text_color: Some(ink),
            border: rounded(RADIUS, theme.palette().text),
            ..Default::default()
        },
    }
}

/// Radio button drawn in the block's ink colour on the painted swatches.
pub fn side_radio(swatch: Swatch) -> impl Fn(&Theme, radio::Status) -> radio::Style {
    move |theme, status| {
        let base = radio::default(theme, status);
        match swatch.colors() {
            None => base,
            Some((fill, ink)) => radio::Style {
                background: fill,
                dot_color: ink,
                border_color: ink,
                text_color: Some(ink),
                ..base
            },
        }
    }
}

pub fn muted(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(tokens(theme).muted),
    }
}
