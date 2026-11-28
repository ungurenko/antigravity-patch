//! Shared palettes and typography for the native window.
//!
//! Graviton edition: a light, calm Notion/Apple-minimal look in soft
//! salad-green tones — low contrast, generous whitespace, quiet hierarchy.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub struct Palette {
    pub bg: Color32,
    pub chrome: Color32,
    pub card: Color32,
    pub sunken: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub on_accent: Color32,
    pub soft: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

// THEME-NOTES: light salad-green surfaces, one green accent, soft black-green
// ink. Dark mode keeps the same family on graphite with a green cast so the
// accent stays recognisable in both modes.
const LIGHT: Palette = Palette {
    bg: rgb(0xf7f9f2),
    chrome: rgb(0xeff3e6),
    card: rgb(0xfcfdf8),
    sunken: rgb(0xffffff),
    line: rgb(0xe1e8d4),
    text: rgb(0x212a1e),
    muted: rgb(0x74806a),
    accent: rgb(0x6fa254),
    accent_text: rgb(0x55823e),
    on_accent: rgb(0xffffff),
    soft: rgb(0xeaf2df),
    ok: rgb(0x4c8a44),
    warn: rgb(0x9a7b2e),
    bad: rgb(0xb05252),
};

const DARK: Palette = Palette {
    bg: rgb(0x20261d),
    chrome: rgb(0x1b211a),
    card: rgb(0x283022),
    sunken: rgb(0x232b1f),
    line: rgb(0x3b4634),
    text: rgb(0xf1f5ea),
    muted: rgb(0xaebba0),
    accent: rgb(0xaed48e),
    accent_text: rgb(0x9ccb7d),
    on_accent: rgb(0x1f2a16),
    soft: rgb(0x2f3b24),
    ok: rgb(0x9ccb7d),
    warn: rgb(0xe5c578),
    bad: rgb(0xe58c8c),
};

pub fn palette(ui: &egui::Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

pub const RADIUS: u8 = 12;
pub const RADIUS_SMALL: u8 = 9;
/// Installs Inter as the UI face, embedded in the binary.
///
/// Inter is licensed under the SIL Open Font License, so shipping the files
/// inside the exe is fine. The SemiBold face is registered first for the
/// heading/button styles, Regular carries body text. egui's own fonts stay
/// behind them as fallbacks, so a glyph Inter lacks still renders.
fn install_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            "Inter-SemiBold",
            include_bytes!("../../assets/fonts/Inter-SemiBold.ttf").as_slice(),
        ),
        (
            "Inter-Regular",
            include_bytes!("../../assets/fonts/Inter-Regular.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_string(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, name.to_string());
    }
    fonts.font_data.insert(
        "Lucide".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/lucide-panel.ttf"
        ))),
    );
    fonts.families.insert(
        egui::FontFamily::Name("Lucide".into()),
        vec!["Lucide".into()],
    );
    ctx.set_fonts(fonts);
}

pub fn icon_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("Lucide".into()))
}

/// Updates the context's theme preference from persisted settings or user toggle.
pub fn set_preference(ctx: &egui::Context, mode: crate::settings::ThemeMode) {
    let pref = match mode {
        crate::settings::ThemeMode::System => egui::ThemePreference::System,
        crate::settings::ThemeMode::Light => egui::ThemePreference::Light,
        crate::settings::ThemeMode::Dark => egui::ThemePreference::Dark,
    };
    ctx.set_theme(pref);
}

/// Applies the theme to a context. Called once at startup.
///
/// Inter carries the Cyrillic block, so a Russian UI renders fully; egui's
/// default fonts stay as fallback for anything Inter lacks.
pub fn apply(ctx: &egui::Context) {
    install_font(ctx);

    for (theme, colors, mut visuals) in [
        (egui::Theme::Dark, &DARK, egui::Visuals::dark()),
        (egui::Theme::Light, &LIGHT, egui::Visuals::light()),
    ] {
        visuals.panel_fill = colors.bg;
        visuals.window_fill = colors.bg;
        visuals.extreme_bg_color = colors.sunken;
        visuals.faint_bg_color = colors.card;
        visuals.override_text_color = Some(colors.text);
        visuals.hyperlink_color = colors.accent_text;
        let radius = CornerRadius::same(RADIUS_SMALL);
        for (widget, fill, border) in [
            (
                &mut visuals.widgets.noninteractive,
                colors.card,
                colors.line,
            ),
            (&mut visuals.widgets.inactive, colors.sunken, colors.line),
            (
                &mut visuals.widgets.hovered,
                colors.sunken,
                colors.accent,
            ),
            (&mut visuals.widgets.active, colors.soft, colors.accent),
            (&mut visuals.widgets.open, colors.soft, colors.accent),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0, border);
            widget.corner_radius = radius;
        }
        visuals.selection.bg_fill = colors.soft;
        visuals.selection.stroke = Stroke::new(1.0, colors.accent);
        ctx.set_visuals_of(theme, visuals);
    }
    ctx.set_theme(egui::ThemePreference::System);

    ctx.all_styles_mut(|style| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        style.text_styles = [
            (TextStyle::Heading, FontId::new(23.0, Proportional)),
            (TextStyle::Body, FontId::new(15.0, Proportional)),
            (TextStyle::Button, FontId::new(15.0, Proportional)),
            (TextStyle::Small, FontId::new(13.0, Proportional)),
            (
                TextStyle::Monospace,
                FontId::new(13.5, egui::FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.interact_size.y = 30.0;
        // Always visible and taking its own column, not floating over the
        // content: a bar that only appears on hover leaves no sign that there is
        // more below, and this window is taller than it fits.
        style.spacing.scroll.floating = false;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.bar_inner_margin = 2.0;
        style.spacing.scroll.bar_outer_margin = 0.0;
    });
}
