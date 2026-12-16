//! Chunky arcade widget styling: stroked buttons, outlined Fredoka labels,
//! anchored rects and discs. Colours that differ per game live in [`Theme`];
//! games keep their named colours as constants and build a theme from them.

use std::sync::{Arc, Mutex};

use glam::Vec2;
use repose_core::prelude::{Color, Modifier, StateColors, View};
use repose_core::text::TextAlign;
use repose_core::{AlignItems, Dp, JustifyContent, PaddingValues, Sp};
use repose_ui::{Box as RBox, Spacer, TextStyle as _, ViewExt as _};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub ink: Color,
    pub cream: Color,
    pub button_shadow: Color,
    pub font: &'static str,
    pub touch_bg: Color,
    pub touch_ring: Color,
    pub touch_shadow: Color,
    pub touch_knob: Color,
    pub touch_knob_dark: Color,
    pub touch_center: Color,
}

/// The template game's colours; games with their own identity build a theme
/// from their palette constants instead.
pub const DEFAULT_THEME: Theme = Theme {
    ink: Color(0x1E, 0x2A, 0x4A, 0xFF),
    cream: Color(0xFF, 0xF8, 0xEA, 0xFF),
    button_shadow: Color(0x1E, 0x2A, 0x4A, 0x33),
    font: "Fredoka",
    touch_bg: Color(0xFF, 0xF8, 0xEA, 0x99),
    touch_ring: Color(0x1E, 0x2A, 0x4A, 0xFF),
    touch_shadow: Color(0x1E, 0x2A, 0x4A, 0x22),
    touch_knob: Color(0xFF, 0xFF, 0xFF, 0xFF),
    touch_knob_dark: Color(0xC9, 0xD8, 0xEE, 0xFF),
    touch_center: Color(0x1E, 0x2A, 0x4A, 0xFF),
};

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
        (a.3 as f32 + (b.3 as f32 - a.3 as f32) * t) as u8,
    )
}

pub fn lighten(c: Color, t: f32) -> Color {
    mix(c, Color(0xFF, 0xFF, 0xFF, 0xFF), t)
}

pub fn rect(vp: [f32; 2], s: f32, anchor: [f32; 4], offset: [f32; 4]) -> Modifier {
    let left = anchor[0] * vp[0] + offset[0] * s;
    let top = anchor[1] * vp[1] + offset[1] * s;
    let right = anchor[2] * vp[0] + offset[2] * s;
    let bottom = anchor[3] * vp[1] + offset[3] * s;
    Modifier::new()
        .absolute()
        .offset_left(Dp(left))
        .offset_top(Dp(top))
        .offset_right(Dp((vp[0] - right).max(0.0)))
        .offset_bottom(Dp((vp[1] - bottom).max(0.0)))
}

pub fn chip(theme: &Theme, bg: Color, s: f32) -> Modifier {
    Modifier::new()
        .background(bg)
        .border(Dp(2.5 * s), theme.ink, Dp(14.0 * s))
        .padding_values(PaddingValues {
            left: Dp(14.0 * s),
            right: Dp(14.0 * s),
            top: Dp(6.0 * s),
            bottom: Dp(6.0 * s),
        })
}

/// A stroked circle used for telegraphs: an empty ring reads as a warning
/// without painting over whatever it surrounds.
pub fn ring(vp: [f32; 2], s: f32, at: Vec2, r: f32, width: f32, color: Color) -> View {
    RBox(
        rect(vp, s, [0.0; 4], [at.x - r, at.y - r, at.x + r, at.y + r])
            .border(Dp(width * s), color, Dp(r * s))
            .background(Color(0, 0, 0, 0))
            .hit_passthrough(),
    )
    .child(Spacer())
}

pub fn chunky(theme: &Theme, bg: Color, pad_x: f32, pad_y: f32, s: f32) -> Modifier {
    Modifier::new()
        .state_colors(StateColors {
            default: bg,
            hovered: lighten(bg, 0.08),
            focused: lighten(bg, 0.04),
            pressed: mix(bg, theme.ink, 0.16),
            disabled: mix(bg, theme.ink, 0.30),
            dragged: mix(bg, theme.ink, 0.16),
        })
        .border(Dp(3.0 * s), theme.ink, Dp(16.0 * s))
        .padding_values(PaddingValues {
            left: Dp(pad_x * s),
            right: Dp(pad_x * s),
            top: Dp(pad_y * s),
            bottom: Dp(pad_y * s),
        })
        .shadow_with_color(Dp(0.0), Dp(5.0 * s), theme.button_shadow)
        .align_items(AlignItems::CENTER)
        .justify_content(JustifyContent::CENTER)
        .focusable(true)
}

pub fn label(theme: &Theme, m: Modifier, text: &str, size: f32, fill: Color, s: f32) -> View {
    let outline = (size / 3.0).max(2.5);
    repose_ui::Text(text.to_string())
        .size(Sp(size * s))
        .text_align(TextAlign::Center)
        .font_family(theme.font)
        .color(fill)
        .outlined(0.42 * outline / size, theme.ink)
        .single_line()
        .overflow_visible()
        .modifier(m)
}

pub fn label_plain(theme: &Theme, m: Modifier, text: &str, size: f32, fill: Color, s: f32) -> View {
    repose_ui::Text(text.to_string())
        .size(Sp(size * s))
        .text_align(TextAlign::Center)
        .font_family(theme.font)
        .color(fill)
        .single_line()
        .overflow_visible()
        .modifier(m)
}

pub fn disc(vp: [f32; 2], s: f32, at: [f32; 2], r: f32, color: Color) -> View {
    RBox(
        rect(
            vp,
            s,
            [0.0; 4],
            [at[0] - r, at[1] - r, at[0] + r, at[1] + r],
        )
        .background(color)
        .clip_rounded(Dp(r * s))
        .hit_passthrough(),
    )
    .child(Spacer())
}

pub const ICON_BUTTON: f32 = 46.0;
const ICON_GLYPH: f32 = 26.0;
pub const MATERIAL_SYMBOLS: &str = "Material Symbols Outlined";

pub fn icon(theme: &Theme, name: &str, size: f32, s: f32) -> View {
    icon_with(theme, name, size, s, theme.ink)
}

pub fn icon_with(theme: &Theme, name: &str, size: f32, s: f32, fill: Color) -> View {
    let _ = theme;
    repose_ui::Text(name.to_string())
        .size(Sp(size * s))
        .text_align(TextAlign::Center)
        .font_family(MATERIAL_SYMBOLS)
        .color(fill)
        .single_line()
        .overflow_visible()
        .modifier(Modifier::new())
}

pub fn icon_button<A: Copy + Send + Sync + 'static>(
    theme: &Theme,
    name: &str,
    s: f32,
    action: A,
    sink: &Arc<Mutex<Vec<A>>>,
    disabled: bool,
) -> View {
    let sink = sink.clone();
    repose_material::material3::FilledIconButton(
        icon(theme, name, ICON_GLYPH, s),
        move || {
            sink.lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(action);
        },
        repose_material::material3::IconButtonConfig {
            enabled: !disabled,
            colors: repose_material::material3::IconButtonColors {
                container_color: theme.cream,
                content_color: theme.ink,
                disabled_container_color: mix(theme.cream, theme.ink, 0.18),
                disabled_content_color: mix(theme.ink, theme.cream, 0.45),
            },
            container_size: Some(Dp(ICON_BUTTON * s)),
            shape_radius: Some(Dp(12.0 * s)),
            ..Default::default()
        },
    )
}
