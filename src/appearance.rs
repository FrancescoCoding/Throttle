//! Appearance options layered on top of the active theme: corner rounding,
//! density, UI scale, shadows, button frames, font and accent overrides.
//!
//! Every default is a no-op, so `Appearance::default()` leaves egui's stock
//! style exactly as it is. `apply` must run after `theme::apply`, which
//! resets both stock visuals.

use eframe::egui::{self, CornerRadius, Id, Shadow, Spacing, Ui, vec2};
use serde::{Deserialize, Serialize};

use crate::i18n::tr;
use crate::theme::{self, Accents};

/// Corner rounding of widgets, windows and menus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Corners {
    /// Square corners.
    None,
    /// Clearly rounded.
    Round,
    /// Fully rounded buttons and inputs.
    Pill,
    /// egui's stock radii (no change). Last so unknown values land here.
    #[default]
    #[serde(other)]
    Subtle,
}

impl Corners {
    /// Menu order.
    pub const ALL: [Corners; 4] = [
        Corners::None,
        Corners::Subtle,
        Corners::Round,
        Corners::Pill,
    ];
}

/// Spacing and row height preset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    /// Tighter padding and shorter rows.
    Compact,
    /// Looser padding and taller rows.
    Spacious,
    /// egui's stock spacing (no change). Last so unknown values land here.
    #[default]
    #[serde(other)]
    Normal,
}

impl Density {
    /// Menu order.
    pub const ALL: [Density; 3] = [Density::Compact, Density::Normal, Density::Spacious];

    /// Height of a table row and of the table header.
    pub fn row_height(self) -> f32 {
        match self {
            Density::Compact => 16.0,
            Density::Normal => 20.0,
            Density::Spacious => 26.0,
        }
    }
}

/// Which font family the whole UI uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Font {
    /// The bundled monospace font everywhere.
    Monospace,
    /// egui's stock proportional font (no change). Last so unknown values
    /// land here.
    #[default]
    #[serde(other)]
    Default,
}

impl Font {
    /// Menu order.
    pub const ALL: [Font; 2] = [Font::Default, Font::Monospace];
}

/// Custom accent colours as `#rrggbb` strings, overriding the theme's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccentOverride {
    /// Download traffic colour.
    pub down: String,
    /// Upload traffic colour.
    pub up: String,
    /// Blocked traffic and error colour.
    pub block: String,
}

/// The scale steps offered in the Customise window, as zoom factors.
pub const SCALE_STEPS: [f32; 6] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5];

/// User appearance preferences, persisted in `Settings::appearance`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Corner rounding of widgets, windows and menus.
    pub corners: Corners,
    /// Spacing and table row height preset.
    pub density: Density,
    /// UI zoom factor; 1.0 is stock. Clamped to `0.8..=1.5` on apply.
    pub scale: f32,
    /// Shadows under menus, popups and windows.
    pub shadows: bool,
    /// Alternating table row fill.
    pub stripes: bool,
    /// Framed buttons (false draws flat text buttons).
    pub button_frames: bool,
    /// Font family for the whole UI.
    pub font: Font,
    /// Draw the rate and total columns in the monospace font.
    pub numbers_monospace: bool,
    /// Custom accents; `None` uses the theme's.
    pub accent_override: Option<AccentOverride>,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            corners: Corners::Subtle,
            density: Density::Normal,
            scale: 1.0,
            shadows: true,
            stripes: true,
            button_frames: true,
            font: Font::Default,
            numbers_monospace: false,
            accent_override: None,
        }
    }
}

impl Appearance {
    /// The accent override as colours, if set and fully parseable.
    pub fn accents(&self) -> Option<Accents> {
        let o = self.accent_override.as_ref()?;
        Some(Accents {
            down: theme::parse_hex(&o.down)?,
            up: theme::parse_hex(&o.up)?,
            block: theme::parse_hex(&o.block)?,
        })
    }
}

/// Apply `a` on top of the current visuals of both egui themes and set the
/// zoom factor. With `Appearance::default()` this changes nothing.
pub fn apply(ctx: &egui::Context, a: &Appearance) {
    // `theme::apply` resets the visuals but not the spacing, so `Normal`
    // writes egui's stock spacing back. When nothing was changed before,
    // that rewrites the same values and stays a no-op.
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        let radii = match a.corners {
            Corners::None => Some((CornerRadius::ZERO, CornerRadius::ZERO)),
            Corners::Subtle => None,
            Corners::Round => Some((CornerRadius::same(6), CornerRadius::same(10))),
            Corners::Pill => Some((CornerRadius::same(12), CornerRadius::same(12))),
        };
        if let Some((widget, window)) = radii {
            let w = &mut v.widgets;
            for state in [
                &mut w.noninteractive,
                &mut w.inactive,
                &mut w.hovered,
                &mut w.active,
                &mut w.open,
            ] {
                state.corner_radius = widget;
            }
            v.window_corner_radius = window;
            v.menu_corner_radius = window;
        }
        if !a.shadows {
            v.window_shadow = Shadow::NONE;
            v.popup_shadow = Shadow::NONE;
        }
        if !a.button_frames {
            v.button_frame = false;
        }

        let stock = Spacing::default();
        let (item, button, row, menu) = match a.density {
            Density::Compact => (vec2(6.0, 2.0), vec2(3.0, 0.0), 16.0, 1.0),
            Density::Normal => (
                stock.item_spacing,
                stock.button_padding,
                stock.interact_size.y,
                stock.menu_spacing,
            ),
            Density::Spacious => (vec2(10.0, 6.0), vec2(8.0, 4.0), 26.0, 4.0),
        };
        let sp = &mut style.spacing;
        sp.item_spacing = item;
        sp.button_padding = button;
        sp.interact_size.y = row;
        sp.menu_spacing = menu;
    });

    apply_font(ctx, a.font);

    let zoom = a.scale.clamp(0.8, 1.5);
    if (zoom - ctx.zoom_factor()).abs() > f32::EPSILON {
        ctx.set_zoom_factor(zoom);
    }
}

/// Memory id remembering which `Font` is installed.
fn font_id() -> Id {
    Id::new("throttle_appearance_font")
}

/// Switch the UI font family, remembering what was installed so that the
/// default never calls `set_fonts` (which compares the font data).
/// The definitions come from `i18n::font`, which is also what puts the CJK
/// fallback in: `set_fonts` replaces the whole stack, so building it here
/// would drop Chinese back to tofu boxes whenever the family changed.
fn apply_font(ctx: &egui::Context, font: Font) {
    // `None` means nothing was installed yet, which is different from "the
    // default was installed": defaulting to `Font::Default` here would skip
    // the very first call and leave the stock fonts (no CJK face) in place.
    let current = ctx.data(|d| d.get_temp::<Font>(font_id()));
    if current == Some(font) {
        return;
    }
    ctx.set_fonts(crate::i18n::font::definitions(font == Font::Monospace));
    ctx.data_mut(|d| d.insert_temp(font_id(), font));
}

/// The stock accents offered when custom accents are switched on.
const STOCK_ACCENTS: [&str; 3] = ["#4caf50", "#2196f3", "#e53935"];

/// The body of the Customise window. Returns true when anything changed,
/// so the caller can re-apply and save.
pub fn customise_ui(ui: &mut Ui, a: &mut Appearance, language: &mut String) -> bool {
    let mut changed = false;

    egui::Grid::new("customise_grid")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            ui.label(tr!(CsCorners)).on_hover_text(tr!(CsCornersHint));
            ui.horizontal(|ui| {
                for c in Corners::ALL {
                    changed |= ui
                        .radio_value(&mut a.corners, c, corners_label(c))
                        .changed();
                }
            });
            ui.end_row();

            ui.label(tr!(CsDensity)).on_hover_text(tr!(CsDensityHint));
            ui.horizontal(|ui| {
                for d in Density::ALL {
                    changed |= ui
                        .radio_value(&mut a.density, d, density_label(d))
                        .changed();
                }
            });
            ui.end_row();

            ui.label(tr!(CsScale)).on_hover_text(tr!(CsScaleHint));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for step in SCALE_STEPS {
                        let selected = (a.scale - step).abs() < 0.001;
                        let label = format!("{}%", (step * 100.0).round() as i32);
                        if ui.selectable_label(selected, label).clicked() && !selected {
                            a.scale = step;
                            changed = true;
                        }
                    }
                });
                ui.weak(tr!(CsScaleHint2));
            });
            ui.end_row();

            ui.label(tr!(CsFont)).on_hover_text(tr!(CsFontHint));
            ui.horizontal(|ui| {
                for f in Font::ALL {
                    changed |= ui.radio_value(&mut a.font, f, font_label(f)).changed();
                }
            });
            ui.end_row();

            ui.label(tr!(CsLanguage)).on_hover_text(tr!(CsLanguageHint));
            ui.horizontal(|ui| {
                // "Follow Windows" is a real choice of its own: without it,
                // picking a language once is one-way until "Reset to
                // defaults", which resets the look as well.
                let follows_system = crate::i18n::Lang::from_id(language).is_none();
                if ui.radio(follows_system, tr!(CsLanguageSystem)).clicked() && !follows_system {
                    *language = "system".to_string();
                    changed = true;
                }
                // Each language is offered in its own script, so the picker
                // is usable even when the current language is unreadable.
                for &lang in crate::i18n::Lang::ALL {
                    let selected =
                        !follows_system && crate::i18n::Lang::from_id(language) == Some(lang);
                    if ui.radio(selected, lang.label()).clicked() && !selected {
                        *language = lang.id().to_string();
                        changed = true;
                    }
                }
            });
            ui.end_row();

            ui.label(tr!(CsDetails));
            ui.vertical(|ui| {
                changed |= ui
                    .checkbox(&mut a.shadows, tr!(CsShadows))
                    .on_hover_text(tr!(CsShadowsHint))
                    .changed();
                changed |= ui
                    .checkbox(&mut a.stripes, tr!(CsStripes))
                    .on_hover_text(tr!(CsStripesHint))
                    .changed();
                changed |= ui
                    .checkbox(&mut a.button_frames, tr!(CsButtonFrames))
                    .on_hover_text(tr!(CsButtonFramesHint))
                    .changed();
                changed |= ui
                    .checkbox(&mut a.numbers_monospace, tr!(CsMonoNumbers))
                    .on_hover_text(tr!(CsMonoNumbersHint))
                    .changed();
            });
            ui.end_row();

            ui.label(tr!(CsAccents));
            ui.vertical(|ui| {
                let mut custom = a.accent_override.is_some();
                if ui
                    .checkbox(&mut custom, tr!(CsCustomAccents))
                    .on_hover_text(tr!(CsCustomAccentsHint))
                    .changed()
                {
                    a.accent_override = custom.then(|| {
                        let [down, up, block] = STOCK_ACCENTS.map(String::from);
                        AccentOverride { down, up, block }
                    });
                    changed = true;
                }
                if let Some(o) = a.accent_override.as_mut() {
                    for ((label, value), stock) in [
                        (tr!(CsAccentDownload), &mut o.down),
                        (tr!(CsAccentUpload), &mut o.up),
                        (tr!(CsAccentBlocked), &mut o.block),
                    ]
                    .into_iter()
                    .zip(STOCK_ACCENTS)
                    {
                        ui.horizontal(|ui| {
                            let mut colour = theme::parse_hex(value)
                                .or_else(|| theme::parse_hex(stock))
                                .unwrap_or_default();
                            if ui.color_edit_button_srgba(&mut colour).changed() {
                                *value = theme::to_hex(colour);
                                changed = true;
                            }
                            ui.label(label);
                        });
                    }
                }
            });
            ui.end_row();
        });

    ui.separator();
    if ui
        .button(tr!(CsReset))
        .on_hover_text(tr!(CsResetHint))
        .clicked()
        && *a != Appearance::default()
    {
        *a = Appearance::default();
        changed = true;
    }
    changed
}

fn corners_label(c: Corners) -> &'static str {
    match c {
        Corners::None => tr!(CsCornerNone),
        Corners::Subtle => tr!(CsCornerSubtle),
        Corners::Round => tr!(CsCornerRound),
        Corners::Pill => tr!(CsCornerPill),
    }
}

fn density_label(d: Density) -> &'static str {
    match d {
        Density::Compact => tr!(CsDensityCompact),
        Density::Normal => tr!(CsDensityNormal),
        Density::Spacious => tr!(CsDensitySpacious),
    }
}

fn font_label(f: Font) -> &'static str {
    match f {
        Font::Default => tr!(CsFontDefault),
        Font::Monospace => tr!(CsFontMonospace),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Theme;

    #[test]
    fn default_apply_is_a_no_op() {
        let ctx = egui::Context::default();
        apply(&ctx, &Appearance::default());
        // `Style` as a whole never compares equal (its number formatter is a
        // function pointer), so compare the parts the options touch.
        for theme in [Theme::Dark, Theme::Light] {
            let got = ctx.style_of(theme);
            let want = theme.default_style();
            assert_eq!(got.visuals, want.visuals);
            assert_eq!(got.spacing, want.spacing);
            assert_eq!(got.text_styles, want.text_styles);
        }
        assert_eq!(ctx.zoom_factor(), 1.0);
    }

    #[test]
    fn options_reach_both_themes_and_normal_restores_spacing() {
        let ctx = egui::Context::default();
        let a = Appearance {
            corners: Corners::None,
            density: Density::Compact,
            shadows: false,
            button_frames: false,
            ..Appearance::default()
        };
        apply(&ctx, &a);
        for theme in [Theme::Dark, Theme::Light] {
            let s = ctx.style_of(theme);
            assert_eq!(s.visuals.widgets.inactive.corner_radius, CornerRadius::ZERO);
            assert_eq!(s.visuals.window_corner_radius, CornerRadius::ZERO);
            assert_eq!(s.visuals.window_shadow, Shadow::NONE);
            assert_eq!(s.visuals.popup_shadow, Shadow::NONE);
            assert!(!s.visuals.button_frame);
            assert_eq!(s.spacing.item_spacing, vec2(6.0, 2.0));
            assert_eq!(s.spacing.interact_size.y, 16.0);
        }
        // Switching back: theme::apply resets the visuals, apply the spacing.
        crate::theme::apply(&ctx, crate::theme::DEFAULT_ID, &[]);
        apply(&ctx, &Appearance::default());
        for theme in [Theme::Dark, Theme::Light] {
            let got = ctx.style_of(theme);
            let want = theme.default_style();
            assert_eq!(got.visuals, want.visuals);
            assert_eq!(got.spacing, want.spacing);
        }
    }

    /// A palette plus corner, shadow and font changes, then back to the
    /// default theme and appearance: both styles must be stock again.
    #[test]
    fn default_theme_and_appearance_restore_stock_after_a_palette() {
        use eframe::egui::{ThemePreference, Visuals};
        let ctx = egui::Context::default();
        let palette = crate::theme::builtin()
            .next()
            .expect("bundled palettes exist");
        crate::theme::apply(&ctx, &palette.id, &[]);
        let a = Appearance {
            corners: Corners::Pill,
            shadows: false,
            font: Font::Monospace,
            ..Appearance::default()
        };
        apply(&ctx, &a);
        let changed = if palette.dark {
            Theme::Dark
        } else {
            Theme::Light
        };
        assert_ne!(
            ctx.style_of(changed).visuals,
            changed.default_style().visuals
        );
        assert_ne!(ctx.style_of(Theme::Light).visuals, Visuals::light());

        crate::theme::apply(&ctx, crate::theme::DEFAULT_ID, &[]);
        apply(&ctx, &Appearance::default());
        for theme in [Theme::Dark, Theme::Light] {
            let got = ctx.style_of(theme);
            let want = theme.default_style();
            assert_eq!(got.visuals, want.visuals);
            assert_eq!(got.spacing, want.spacing);
            assert_eq!(got.text_styles, want.text_styles);
        }
        assert_eq!(ctx.options(|o| o.theme_preference), ThemePreference::System);
        assert_eq!(
            ctx.data(|d| d.get_temp::<Font>(font_id())),
            Some(Font::Default),
            "the stock font family is installed again"
        );
    }

    #[test]
    fn pill_corners_and_spacious_density() {
        let ctx = egui::Context::default();
        let a = Appearance {
            corners: Corners::Pill,
            density: Density::Spacious,
            ..Appearance::default()
        };
        apply(&ctx, &a);
        for theme in [Theme::Dark, Theme::Light] {
            let s = ctx.style_of(theme);
            assert_eq!(
                s.visuals.widgets.hovered.corner_radius,
                CornerRadius::same(12)
            );
            assert_eq!(s.visuals.menu_corner_radius, CornerRadius::same(12));
            assert_eq!(s.spacing.button_padding, vec2(8.0, 4.0));
            assert_eq!(s.spacing.menu_spacing, 4.0);
        }
    }

    /// The flag exists so that an unchanged family does not rebuild the font
    /// stack every frame. A fresh context has no flag at all, and the first
    /// `apply_font` must install the stack anyway: that is what puts the CJK
    /// face in, and skipping it left Chinese as tofu boxes.
    #[test]
    fn font_flag_tracks_the_installed_family() {
        let ctx = egui::Context::default();
        let flag = |ctx: &egui::Context| ctx.data(|d| d.get_temp::<Font>(font_id()));
        assert_eq!(flag(&ctx), None, "nothing installed yet");
        apply_font(&ctx, Font::Default);
        assert_eq!(flag(&ctx), Some(Font::Default), "the first call installs");
        apply_font(&ctx, Font::Monospace);
        assert_eq!(flag(&ctx), Some(Font::Monospace));
        apply_font(&ctx, Font::Default);
        assert_eq!(flag(&ctx), Some(Font::Default));
    }

    #[test]
    fn scale_is_clamped() {
        let ctx = egui::Context::default();
        let a = Appearance {
            scale: 3.0,
            ..Appearance::default()
        };
        apply(&ctx, &a);
        // The new zoom factor takes effect at the start of the next pass.
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        assert_eq!(ctx.zoom_factor(), 1.5);
    }

    #[test]
    fn unknown_enum_values_fall_back_to_defaults() {
        let a: Appearance =
            serde_json::from_str(r#"{"corners":"hexagonal","density":"huge","font":"comic"}"#)
                .unwrap();
        assert_eq!(a, Appearance::default());
    }

    #[test]
    fn partial_object_keeps_other_defaults() {
        let a: Appearance = serde_json::from_str(r#"{"shadows":false}"#).unwrap();
        assert!(!a.shadows);
        assert_eq!(a.scale, 1.0);
        assert!(a.stripes);
    }

    #[test]
    fn accent_override_parses_or_is_none() {
        let mut a = Appearance::default();
        assert!(a.accents().is_none());
        a.accent_override = Some(AccentOverride {
            down: "#00ff00".into(),
            up: "#0000ff".into(),
            block: "#ff0000".into(),
        });
        assert!(a.accents().is_some());
        a.accent_override.as_mut().unwrap().up = "blue".into();
        assert!(a.accents().is_none());
    }

    /// A fresh context plus the default appearance must end up with the CJK
    /// face: the first `apply` used to skip `set_fonts` because the remembered
    /// font defaulted to "default", leaving the stock fonts in place and every
    /// Chinese character a tofu box.
    #[test]
    fn the_first_apply_installs_the_font_stack() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();

        apply(&ctx, &Appearance::default());

        // `set_fonts` is queued; one pass picks it up.
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();

        let font = egui::FontId::new(20.0, eframe::egui::FontFamily::Proportional);
        let measured = ctx.fonts_mut(|f| {
            f.layout_no_wrap("设置".to_owned(), font, egui::Color32::WHITE)
                .size()
                .x
        });
        // Two CJK characters at 20 points are two ems wide.
        assert!(
            (measured - 40.0).abs() < 0.5,
            "the default appearance did not install the CJK face: {measured} points"
        );
    }
}
