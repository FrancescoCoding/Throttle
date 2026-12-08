//! The bundled CJK font.
//!
//! egui's stock fonts cover Latin and emoji only, so without this every
//! Chinese character would render as a tofu box. The face is appended to the
//! fallback list of each family, never prepended: Latin text keeps egui's own
//! look, and only characters the stock fonts lack ever reach this one.
//!
//! It is installed **whatever the UI language is**. Two reasons: switching
//! language then never has to touch the fonts, and an English UI still shows
//! Chinese process paths (`C:\用户\...`) instead of boxes.
//!
//! The file is Noto Sans SC, subset to GB2312 (the 6763 ideographs **and** its
//! symbol area), ASCII and the general punctuation the interface uses: 1.5 MB
//! instead of 8 MB. See `assets/fonts/OFL.txt` for its licence.
//!
//! The symbol area matters more than it looks. A first attempt subset only the
//! ideographs (`U+4E00` upwards) and every fullwidth comma, colon and
//! semicolon in the Chinese sentences came out as a tofu box, because those
//! live at `U+FF00` and GB2312 puts them in its 0xA1-0xA9 block. The test
//! below walks the whole string table, so the next subset cannot lose them
//! quietly.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Key of the font in `FontDefinitions::font_data`.
pub const CJK_FONT_NAME: &str = "throttle-cjk";

/// The subset face. `include_bytes!` keeps the exe self-contained; the path
/// is checked at compile time.
static CJK_FONT: &[u8] = include_bytes!("../../assets/fonts/NotoSansSC-Regular.otf");

/// The two families the UI uses.
const FAMILIES: [FontFamily; 2] = [FontFamily::Proportional, FontFamily::Monospace];

/// Characters that exist only in the CJK block: if they render, the face is
/// in place. Test-only: nothing in the running app needs a probe string.
#[cfg(test)]
const PROBE: &str = "限速峰阁";

/// The font stack for `ctx`: egui's stock fonts plus the CJK fallback.
///
/// `monospace` asks for the monospace family to be used everywhere, which is
/// what `appearance::apply_font` switches on. Both cases get the CJK face, so
/// turning on monospace can never drop Chinese back to tofu boxes.
///
/// This is the single place that builds a `FontDefinitions`, and that matters:
/// `Context::set_fonts` replaces the whole stack, so a second builder that
/// forgot the CJK face would silently undo this one.
pub fn definitions(monospace: bool) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    if monospace {
        let mono = fonts
            .families
            .get(&FontFamily::Monospace)
            .cloned()
            .unwrap_or_default();
        fonts.families.insert(FontFamily::Proportional, mono);
    }
    fonts.font_data.insert(
        CJK_FONT_NAME.to_owned(),
        Arc::new(FontData::from_static(CJK_FONT)),
    );
    for family in FAMILIES {
        // The default definitions always carry both families; the entry API
        // covers a set that somehow does not.
        fonts
            .families
            .entry(family)
            .or_default()
            .push(CJK_FONT_NAME.to_owned());
    }
    fonts
}

/// Install the CJK face with the stock family choice.
///
/// `set_fonts` takes effect at the start of the next pass, so a caller that
/// needs the glyphs immediately (a test) runs another pass first.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(definitions(false));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, Tr};

    /// The face really is in the bytes: an OpenType font with CFF outlines
    /// starts with "OTTO".
    #[test]
    fn the_bundled_file_is_an_opentype_face() {
        assert_eq!(&CJK_FONT[..4], b"OTTO");
    }

    /// The file must stay small enough to justify bundling it.
    #[test]
    fn the_subset_is_small() {
        assert!(
            CJK_FONT.len() < 3 * 1024 * 1024,
            "font is {} bytes, the subset was not applied",
            CJK_FONT.len()
        );
    }

    /// The probe has to be inside the block the subset covers (GB2312 is all
    /// CJK Unified Ideographs), or the width check below measures nothing.
    #[test]
    fn the_probe_characters_are_cjk() {
        for c in PROBE.chars() {
            assert!(
                ('\u{4e00}'..='\u{9fff}').contains(&c),
                "{c} is outside the block the subset covers"
            );
        }
    }

    /// Every builder path carries the CJK face, in both families, last in the
    /// fallback list so Latin keeps egui's own face.
    #[test]
    fn both_family_choices_include_the_cjk_face() {
        for monospace in [false, true] {
            let fonts = definitions(monospace);
            assert!(
                fonts.font_data.contains_key(CJK_FONT_NAME),
                "font_data lacks the CJK face (monospace: {monospace})"
            );
            for family in FAMILIES {
                let list = fonts.families.get(&family).expect("family exists");
                assert!(
                    list.contains(&CJK_FONT_NAME.to_owned()),
                    "{family:?} lacks the CJK fallback (monospace: {monospace})"
                );
                assert_eq!(list.last().map(String::as_str), Some(CJK_FONT_NAME));
            }
        }
    }

    /// Width of `text` as a live context lays it out, in points.
    ///
    /// `has_glyphs` is not usable for this: epaint reports a face as missing
    /// whenever the character resolves to the replacement glyph, which is not
    /// how a fallback chain is meant to be probed. The laid-out width is the
    /// honest signal - a CJK character is exactly one em wide in the subset
    /// face, and a tofu box is not.
    fn width(ctx: &egui::Context, family: FontFamily, text: &str) -> f32 {
        let font = egui::FontId::new(20.0, family);
        ctx.fonts_mut(|f| {
            f.layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
                .size()
                .x
        })
    }

    /// A context that has run one pass, with the given definitions applied.
    fn context(monospace: bool) -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_fonts(definitions(monospace));
        // `set_fonts` only queues the definitions: they are picked up at the
        // start of the next pass. The texture deltas a pass produces belong
        // to a renderer we do not have, so they are cleared (epaint panics if
        // they are simply dropped).
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        ctx
    }

    /// The real check: Chinese is laid out at the face's own advance (one em
    /// per character, so 4 characters at 20 points are 80 points wide), in
    /// both family choices.
    #[test]
    fn chinese_is_laid_out_by_the_cjk_face() {
        const TEXT: &str = "设置下载";
        let expected = 20.0 * TEXT.chars().count() as f32;
        for monospace in [false, true] {
            let ctx = context(monospace);
            for family in FAMILIES {
                let measured = width(&ctx, family.clone(), TEXT);
                assert!(
                    (measured - expected).abs() < 0.5,
                    "{family:?} laid out {TEXT} as {measured} points, expected {expected} (monospace: {monospace})"
                );
            }
        }
    }

    /// A context with the CJK face must lay Chinese out differently from one
    /// without it, which is what proves the measurement above is not passing
    /// by accident.
    #[test]
    fn the_face_changes_the_measurement() {
        const TEXT: &str = "设置下载";
        let bare = egui::Context::default();
        let mut output = bare.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        let without = width(&bare, FontFamily::Proportional, TEXT);

        let with = width(&context(false), FontFamily::Proportional, TEXT);
        assert!(
            (without - with).abs() > 0.5,
            "the CJK face made no difference ({without} vs {with})"
        );
    }

    /// Latin keeps egui's own face: adding the CJK fallback must not change
    /// how "Throttle" is measured.
    #[test]
    fn latin_is_untouched() {
        let bare = egui::Context::default();
        let mut output = bare.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        assert_eq!(
            width(&bare, FontFamily::Proportional, "Throttle 100 MB/s"),
            width(
                &context(false),
                FontFamily::Proportional,
                "Throttle 100 MB/s"
            )
        );
    }

    /// A full line of interface Chinese, with punctuation and separators.
    #[test]
    fn a_line_of_interface_chinese_lays_out() {
        let ctx = context(false);
        let line = "设置下载上限 · 最小化到托盘 · 已封禁 · 传输完成后关机";
        let measured = width(&ctx, FontFamily::Proportional, line);
        // Every CJK character is one em; anything much narrower means boxes.
        let cjk_count = line
            .chars()
            .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
            .count();
        assert!(
            measured > 20.0 * cjk_count as f32,
            "{cjk_count} CJK characters laid out as only {measured} points"
        );
    }

    /// Installing twice must not undo the face.
    #[test]
    fn installing_twice_keeps_the_face() {
        let ctx = egui::Context::default();
        install(&ctx);
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        assert!((width(&ctx, FontFamily::Proportional, PROBE) - 20.0 * 4.0).abs() < 0.5);
    }

    /// Every character the table actually uses must be in the face.
    ///
    /// The first subset silently dropped the GB2312 symbol area (U+3000 to
    /// U+FF5E): those are the fullwidth comma, colon and semicolon the Chinese
    /// sentences are full of, so the interface rendered them as tofu boxes.
    /// Latin punctuation looked fine, which is why it went unnoticed.
    ///
    /// This checks the table rather than a sample, so a character added to a
    /// translation later cannot slip through the same way.
    #[test]
    fn every_character_in_the_table_is_in_the_face() {
        let ctx = context(false);
        let font = egui::FontId::new(20.0, FontFamily::Proportional);

        let mut checked = 0;
        for &key in Tr::ALL {
            for &lang in Lang::ALL {
                let text = key.text_in(lang);
                let missing: String = text
                    .chars()
                    .filter(|c| *c != '{' && *c != '}' && !c.is_whitespace())
                    .filter(|c| !ctx.fonts_mut(|f| f.has_glyph(&font, *c)))
                    .collect();
                assert!(
                    missing.is_empty(),
                    "{} has characters the font cannot draw in {}: {missing:?}",
                    key.key(),
                    lang.id()
                );
                checked += text.chars().count();
            }
        }
        assert!(checked > 2000, "only {checked} characters checked");
    }

    /// The punctuation the Chinese sentences rely on, spelled out.
    ///
    /// `has_glyph` is not usable for this on the default fonts (it reports a
    /// missing face whenever the character resolves to the replacement glyph),
    /// but on a context where the CJK face is present and covers the character
    /// it is accurate, so this pins the ones that were missing.
    #[test]
    fn chinese_punctuation_is_in_the_face() {
        let ctx = context(false);
        let font = egui::FontId::new(20.0, FontFamily::Proportional);
        // Fullwidth forms: comma, full stop, colon, semicolon, the brackets a
        // Chinese sentence is punctuated with.
        for c in [
            '\u{FF0C}', '\u{3002}', '\u{FF1A}', '\u{FF1B}', '\u{FF08}', '\u{FF09}', '\u{FF1F}',
            '\u{FF01}', '\u{3001}', '\u{2026}', '\u{00B7}', '\u{2014}',
        ] {
            assert!(
                ctx.fonts_mut(|f| f.has_glyph(&font, c)),
                "the face cannot draw U+{:04X}",
                c as u32
            );
        }
    }
}
