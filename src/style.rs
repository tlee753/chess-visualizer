//! Look and feel, matching tlee753.com (Bootstrap 6 tokens from its site.sass).

use std::sync::LazyLock;

use iced::border::{Border, Radius};
use iced::font::Family;
use iced::theme::Palette;
use iced::widget::{button, container, text_input};
use iced::{Background, Color, Font, Theme, color};

pub const LEXEND: Font = Font {
    family: Family::Name("Lexend"),
    ..Font::DEFAULT
};
pub const LEXEND_BYTES: &[u8] = include_bytes!("../assets/fonts/lexend.ttf");

/// --bs-radius-5 / --bs-radius-7 at 16px per rem.
pub const RADIUS: f32 = 8.0;
pub const RADIUS_LARGE: f32 = 12.0;

/// Light grey drawn between squares (--bs-gray-200).
pub const SQUARE_BORDER: Color = color!(0xc6cbcf);
/// Rounding of each square.
pub const SQUARE_RADIUS: f32 = 4.0;
/// Width of the grey lines between squares.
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

/// The grey lines and outer frame around the squares.
pub fn board_frame(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SQUARE_BORDER.into()),
        border: Border {
            radius: (SQUARE_RADIUS + SQUARE_GAP).into(),
            ..Default::default()
        },
        ..Default::default()
    }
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

pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let t = tokens(theme);
    let base = text_input::default(theme, status);
    let border_color = match status {
        text_input::Status::Focused { .. } => theme.palette().primary,
        _ => t.border,
    };
    text_input::Style {
        background: theme.palette().background.into(),
        border: rounded(RADIUS, border_color),
        placeholder: t.muted,
        ..base
    }
}

pub fn muted(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(tokens(theme).muted),
    }
}
