//! Tests for the language files and the lookup macros.
//!
//! Nothing here reads the process-wide language through a UI: a test that
//! asserts on tr! sets the language first and restores it afterwards, or
//! uses Tr::text_in with an explicit one.
//!
//! Tests about the mechanism walk [`Lang::ALL`], so a new language is checked
//! the moment it is declared. Tests about one language's wording name it.

use super::*;
use std::collections::BTreeSet;

/// The placeholder names a template uses, in sorted order.
fn placeholders(template: &str) -> BTreeSet<&str> {
    let mut out = BTreeSet::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        out.insert(&after[..close]);
        rest = &after[close + 1..];
    }
    out
}

/// A translation is never blank, and a language is not English copied over.
///
/// Some wording is rightly the same as English (File, PID, Throttle,
/// "WinDivert {version}"), so a single identical key proves nothing. A file
/// that is mostly English, though, is a copy that was never translated. Keys
/// a language leaves out are skipped: they fall back to English by design.
#[test]
fn a_translated_key_reads_differently_from_english() {
    for &lang in Lang::ALL {
        if lang == Lang::En {
            continue;
        }
        let mut translated = 0;
        let mut same = Vec::new();
        for &key in Tr::ALL {
            if !key.has_translation(lang) {
                continue;
            }
            let text = key.text_in(lang);
            assert!(
                !text.trim().is_empty(),
                "{} is empty in {}",
                key.key(),
                lang.id()
            );
            translated += 1;
            if text == key.en() {
                same.push(key.key());
            }
        }
        assert!(
            same.len() * 2 < translated.max(1),
            "{} reads the same as English in {} of {translated} keys: {same:?}",
            lang.id(),
            same.len()
        );
    }
}

/// Wording that is deliberately the same in Chinese and English: product and
/// format names, and terms the UI shows in their original form.
const SAME_IN_CHINESE: &[&str] = &[
    "Throttle",
    "WinDivert",
    "PID",
    "GitHub",
    "Windows",
    // Product name plus a version number is the same in both languages.
    "WinDivert {version}",
];

/// Chinese shares a script with none of the English, so only proper nouns may
/// read the same. A key with no Chinese text is skipped: it falls back to
/// English by design, and the completeness test is where it shows up.
#[test]
fn chinese_keeps_only_proper_nouns_in_english() {
    for &key in Tr::ALL {
        if !key.has_translation(Lang::ZhCn) {
            continue;
        }
        let zh = key.text_in(Lang::ZhCn);
        if key.en() == zh {
            assert!(
                SAME_IN_CHINESE.contains(&zh),
                "{} has a Chinese text identical to the English and is not a known proper noun: {zh:?}",
                key.key()
            );
        }
    }
}

#[test]
fn english_is_never_empty() {
    for &key in Tr::ALL {
        assert!(
            !key.en().trim().is_empty(),
            "{} has no English text",
            key.key()
        );
    }
}

/// The test that catches real translation mistakes: a renamed or dropped
/// placeholder leaves a literal "{name}" on screen.
///
/// Every language is checked against English, not just Chinese: a third
/// language would otherwise go unchecked.
#[test]
fn placeholders_match_across_every_language() {
    for &key in Tr::ALL {
        let english = placeholders(key.en());
        for &lang in Lang::ALL {
            if lang == Lang::En || !key.has_translation(lang) {
                continue;
            }
            assert_eq!(
                english,
                placeholders(key.text_in(lang)),
                "{} has different placeholders in {}",
                key.key(),
                lang.id()
            );
        }
    }
}

/// Only named placeholders are supported: a bare pair of braces would be
/// printed literally, and trf! has no way to fill it.
#[test]
fn templates_only_use_named_placeholders() {
    for &key in Tr::ALL {
        for &lang in Lang::ALL {
            let text = key.text_in(lang);
            assert!(
                !text.contains("{}"),
                "{} has a positional placeholder in {}",
                key.key(),
                lang.id()
            );
            for name in placeholders(text) {
                assert!(
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                    "{} has a malformed placeholder {{{name}}} in {}",
                    key.key(),
                    lang.id()
                );
            }
        }
    }
}

#[test]
fn key_names_are_unique() {
    let names: BTreeSet<&str> = Tr::ALL.iter().map(|k| k.key()).collect();
    assert_eq!(names.len(), Tr::ALL.len(), "duplicate key names in en.rs");
}

#[test]
fn the_table_is_not_empty() {
    assert!(Tr::ALL.len() > 100, "only {} keys", Tr::ALL.len());
    assert_eq!(Tr::ALL.len(), Tr::COUNT);
}

/// Every language file lists its keys in the order of `en.rs`, so the files
/// can be read side by side. A key written twice already stops the build.
#[test]
fn language_files_follow_the_english_order() {
    for &lang in Lang::ALL {
        let keys = lang.file_keys();
        for pair in keys.windows(2) {
            assert!(
                pair[0] < pair[1],
                "{} lists {} after {}, the other way round from en.rs",
                lang.id(),
                pair[1].key(),
                pair[0].key()
            );
        }
    }
}

#[test]
fn language_ids_round_trip() {
    for &lang in Lang::ALL {
        assert_eq!(Lang::from_id(lang.id()), Some(lang));
        assert_eq!(Lang::from_id(&lang.id().to_ascii_uppercase()), Some(lang));
        assert_eq!(Lang::from_id(&format!(" {} ", lang.id())), Some(lang));
    }
    // Tolerated spellings, and a value we do not know.
    assert_eq!(Lang::from_id("ZH-CN"), Some(Lang::ZhCn));
    assert_eq!(Lang::from_id(" zh "), Some(Lang::ZhCn));
    assert_eq!(Lang::from_id("en-US"), Some(Lang::En));
    assert_eq!(Lang::from_id("klingon"), None);
}

/// Each language names itself in its own script, so the picker is readable
/// whatever the current language is. No two share a label.
#[test]
fn languages_name_themselves() {
    let labels: BTreeSet<&str> = Lang::ALL.iter().map(|l| l.label()).collect();
    assert_eq!(labels.len(), Lang::ALL.len(), "two languages share a label");
    for &lang in Lang::ALL {
        assert!(
            !lang.label().trim().is_empty(),
            "{} has no label",
            lang.id()
        );
    }
    assert_eq!(Lang::En.label(), "English");
    assert_eq!(Lang::ZhCn.label(), "简体中文");
}

/// What `tr!` reads follows the language set, for every language.
#[test]
fn switching_language_changes_the_wording() {
    let _guard = global_language_lock();
    let previous = Lang::current();
    for &lang in Lang::ALL {
        Lang::set(lang);
        assert_eq!(tr!(MenuFile), Tr::MenuFile.text_in(lang), "{}", lang.id());
        assert_eq!(tr!(CsTitle), Tr::CsTitle.text_in(lang), "{}", lang.id());
    }
    Lang::set(Lang::En);
    assert_eq!(tr!(MenuFile), "File");
    Lang::set(Lang::ZhCn);
    assert_eq!(tr!(MenuFile), "文件");
    Lang::set(previous);
}

/// The whole reason placeholders are named: the same template in two
/// languages puts the value in a different place, and both come out right.
#[test]
fn named_placeholders_fill_in_either_language() {
    assert_eq!(
        trf!(LimitProcess, lang: Lang::En, name = "chrome.exe"),
        "Process: chrome.exe"
    );
    assert_eq!(
        trf!(LimitProcess, lang: Lang::ZhCn, name = "chrome.exe"),
        "进程：chrome.exe"
    );
}

#[test]
fn values_may_be_given_in_any_order() {
    // Template order is {shown} then {total}; the call gives them reversed.
    assert_eq!(
        trf!(FilterCount, lang: Lang::En, total = 300, shown = 12),
        "12 of 300"
    );
}

#[test]
fn a_placeholder_nobody_fills_is_left_alone() {
    // Only one of the two names is supplied: the other stays as written
    // instead of leaving a silent gap in the sentence.
    assert_eq!(trf!(FilterCount, lang: Lang::En, shown = 1), "1 of {total}");
}

/// `resolve` is what `main` feeds the stored setting through, so a fresh
/// install has to land on the system language and an explicit choice has to
/// win over it.
#[test]
fn stored_ids_resolve_to_a_language() {
    for &lang in Lang::ALL {
        assert_eq!(Lang::resolve(lang.id()), lang);
    }
    assert_eq!(Lang::resolve("en"), Lang::En);
    assert_eq!(Lang::resolve("zh-CN"), Lang::ZhCn);
    // "system" (and anything unusable) follows Windows; the value is not
    // asserted since it depends on the machine running the tests.
    assert_eq!(Lang::resolve("system"), Lang::detect_system());
    assert_eq!(Lang::resolve(""), Lang::detect_system());
    assert_eq!(Lang::resolve("klingon"), Lang::detect_system());
}

/// The explicit-language form of `trf!` must not read the process-wide
/// setting, or a test could pass or fail depending on which test ran first.
///
/// No lock: this one asserts precisely that the global is irrelevant.
#[test]
fn trf_with_an_explicit_language_ignores_the_current_one() {
    assert_eq!(
        trf!(LimitProcess, lang: Lang::En, name = "a.exe"),
        "Process: a.exe"
    );
    assert_eq!(
        trf!(LimitProcess, lang: Lang::ZhCn, name = "a.exe"),
        "进程：a.exe"
    );
}

/// Chinese puts the value first where English puts it last; that is the whole
/// reason placeholders are named rather than positional.
#[test]
fn a_reordered_template_keeps_its_values() {
    assert_eq!(
        trf!(FilterCount, lang: Lang::En, shown = 12, total = 300),
        "12 of 300"
    );
    assert_eq!(
        trf!(FilterCount, lang: Lang::ZhCn, shown = 12, total = 300),
        "12 / 300"
    );

    // English opens with the action; Chinese opens with the process and puts
    // the status last. Both name the process and keep every value.
    let en = trf!(
        FinishBannerDownload,
        lang: Lang::En,
        action = "Shut down",
        name = "a.exe",
        status = "quiet, shutting down in 3:00"
    );
    let zh = trf!(
        FinishBannerDownload,
        lang: Lang::ZhCn,
        action = "关机",
        name = "a.exe",
        status = "已安静，3:00 后关机"
    );
    assert_eq!(
        en,
        "Shut down when a.exe finishes downloading: quiet, shutting down in 3:00"
    );
    assert_eq!(zh, "a.exe 下载完成时关机：已安静，3:00 后关机");
}

// ---------------------------------------------------------------------------
// Counts
// ---------------------------------------------------------------------------

/// One takes the singular form; zero and everything above one the plural.
#[test]
fn a_count_picks_its_form() {
    let one = Tr::ProcessCountOne;
    let other = Tr::ProcessCountOther;
    assert_eq!(plural(1, one, other), one);
    for count in [0, 2, 5, 21, 100] {
        assert_eq!(plural(count, one, other), other, "{count}");
    }
    assert_eq!(count_text_in(1, one, other, Lang::En), "1 process");
    assert_eq!(count_text_in(0, one, other, Lang::En), "0 processes");
    assert_eq!(count_text_in(12, one, other, Lang::En), "12 processes");
    assert_eq!(count_text_in(12, one, other, Lang::ZhCn), "12 个进程");
}

/// Both forms of every count key carry `{count}` in every language, so the
/// number never drops out of the sentence.
#[test]
fn every_count_form_shows_the_count() {
    let pairs = [
        (Tr::ProcessCountOne, Tr::ProcessCountOther),
        (Tr::TrayMoreRulesOne, Tr::TrayMoreRulesOther),
    ];
    for (one, other) in pairs {
        for &lang in Lang::ALL {
            for count in [1, 7] {
                let text = count_text_in(count, one, other, lang);
                assert!(
                    text.contains(&count.to_string()) && !text.contains('{'),
                    "{} in {}: {text:?}",
                    plural(count, one, other).key(),
                    lang.id()
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Fallback: a missing translation must not break the interface
// ---------------------------------------------------------------------------

/// A language file with one key, exactly how a new one looks before it is
/// finished. It has to compile and answer for the key it has.
mod partial {
    crate::i18n::translations! {
        CommonClose => "Chiudi";
        CommonCancel => "";
    }
}

/// The case the maintainer asked for: a key a language file leaves out still
/// renders, using the English wording.
#[test]
fn a_key_a_file_leaves_out_falls_back_to_english() {
    assert_eq!(partial::text(Tr::CommonClose), Some("Chiudi"));
    assert_eq!(partial::text(Tr::MenuFile), None);
    // An empty string is how the starter file marks a line nobody has
    // filled in yet, so it counts as left out.
    assert_eq!(partial::text(Tr::CommonCancel), None);
    assert_eq!(partial::KEYS, &[Tr::CommonClose, Tr::CommonCancel]);
    // `None` is what `text_in` turns into the English wording.
    assert_eq!(
        partial::text(Tr::MenuFile).unwrap_or_else(|| Tr::MenuFile.en()),
        "File"
    );
}

/// English answers every key from its own file.
#[test]
fn english_has_every_key() {
    for &key in Tr::ALL {
        assert!(key.has_translation(Lang::En), "{}", key.key());
        assert_eq!(key.text_in(Lang::En), key.en());
    }
}

/// The table itself: every key has English, and `text_in` never returns an
/// empty string in any language.
#[test]
fn every_key_renders_in_every_language() {
    for &key in Tr::ALL {
        assert!(!key.en().trim().is_empty(), "{} has no English", key.key());
        for &lang in Lang::ALL {
            let text = key.text_in(lang);
            assert!(
                !text.trim().is_empty(),
                "{} renders as nothing in {}",
                key.key(),
                lang.id()
            );
        }
    }
}

/// A language marked complete has every key; one that is not is reported.
///
/// English fallback exists so a new string can be added without also writing
/// every translation, and so a partial language can ship. Marking a language
/// complete is the promise that it has caught up, and this holds it to that.
/// Run with `--nocapture` to see what an incomplete language is missing.
#[test]
fn complete_languages_have_every_key() {
    for &lang in Lang::ALL {
        let missing: Vec<&'static str> = Tr::ALL
            .iter()
            .filter(|key| !key.has_translation(lang))
            .map(|key| key.key())
            .collect();
        if missing.is_empty() {
            continue;
        }
        assert!(
            !lang.info().complete,
            "{} is marked complete but has no text for {} key(s): {missing:?}",
            lang.id(),
            missing.len()
        );
        eprintln!(
            "{} has no translation yet for {} key(s): {missing:?}",
            lang.id(),
            missing.len()
        );
    }
}

/// `Lang::ALL` and `LANGS` are two views of the same declaration; check the
/// generated lists agree, since the setting stores a position in them.
#[test]
fn the_language_list_and_the_rows_agree() {
    assert_eq!(Lang::ALL.len(), LANGS.len());
    for (lang, info) in Lang::ALL.iter().zip(LANGS) {
        assert_eq!(*lang, info.lang, "lists are out of order");
        // Every variant resolves to its own row, which is what the picker and
        // the settings id lookup depend on.
        assert_eq!(lang.info().lang, *lang);
        assert_eq!(Lang::from_id(info.id), Some(*lang));
        assert!(!info.label.trim().is_empty(), "{} has no label", info.id);
    }
}

/// English is the fallback, and the fallback is the first entry: the language
/// before any setting is applied is position zero, and an unclaimed Windows
/// language lands on `Lang::En`. A language declared above English would pull
/// those two apart.
#[test]
fn english_is_declared_first() {
    assert_eq!(Lang::ALL[0], Lang::En);
    assert_eq!(LANGS[0].lang, Lang::En);
    assert_eq!(Lang::En.index(), 0);
}

/// Each row names itself in its own script, so the picker stays readable.
#[test]
fn every_language_is_listed_with_its_own_name() {
    for info in LANGS {
        assert!(!info.label.trim().is_empty(), "{} has no label", info.id);
        // The id must look like a language tag, not a copy of the label.
        assert!(
            info.id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "{} is not a language tag",
            info.id
        );
    }
}

/// Adding a language must not need a new match arm anywhere: this checks the
/// two places that could still hard-code one agree with the rows.
#[test]
fn a_new_row_is_all_a_language_needs() {
    // Ids round-trip through the settings value for every row, without a
    // per-language branch in `from_id`.
    for info in LANGS {
        assert_eq!(Lang::resolve(info.id), info.lang);
        for alias in info.aliases {
            assert_eq!(Lang::from_id(alias), Some(info.lang), "alias {alias}");
        }
    }
    // A Windows language no row claims falls back to the first row. The
    // mapping is private, so this goes through a primary id nothing lists.
    assert_eq!(Lang::from_windows_id(0x3FF), Lang::En);
}

/// Tests that must write the process-wide language take this, so they do not
/// step on each other. Cargo runs tests in parallel, and the global is not per
/// thread. `appearance::apply` writes it too, which is why the lock lives here
/// and is used by the tests that read the global directly.
fn global_language_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The backend translates the `Unknown` and `System` row names on its own
/// thread, so the language cannot be thread-local: a worker must see the same
/// language the interface was set to.
#[test]
fn a_worker_thread_sees_the_same_language() {
    let _guard = global_language_lock();
    let previous = Lang::current();
    for &lang in Lang::ALL {
        Lang::set(lang);
        let (seen, text) = std::thread::spawn(|| (Lang::current(), tr!(MenuFile)))
            .join()
            .unwrap();
        assert_eq!(
            seen,
            lang,
            "the backend would not follow a switch to {}",
            lang.id()
        );
        assert_eq!(text, Tr::MenuFile.text_in(lang));
    }
    Lang::set(previous);
}

/// A language that compiled and showed as selected in the picker but left the
/// interface in another language would pass every other test. This walks the
/// round trip through the stored index.
#[test]
fn setting_every_language_takes_effect() {
    let _guard = global_language_lock();
    let previous = Lang::current();
    for &lang in Lang::ALL {
        Lang::set(lang);
        assert_eq!(Lang::current(), lang, "{} did not stick", lang.id());
    }
    Lang::set(previous);
}

/// Traditional Chinese shares the Chinese primary language id but is not
/// served by a Simplified interface, so it falls back to English.
#[test]
fn traditional_chinese_falls_back_to_english() {
    // 0x0404 zh-TW, 0x0C04 zh-HK, 0x1404 zh-MO.
    for id in [0x0404u16, 0x0C04, 0x1404] {
        assert_eq!(
            Lang::from_windows_id(id),
            Lang::En,
            "U+{id:04X} should not land on Simplified"
        );
    }
    // Simplified still does.
    for id in [0x0804u16, 0x1004] {
        assert_eq!(Lang::from_windows_id(id), Lang::ZhCn, "U+{id:04X}");
    }
}

/// A language nobody claims falls back to the first row.
#[test]
fn an_unknown_windows_language_is_english() {
    // 0x0407 is German, which no row claims.
    assert_eq!(Lang::from_windows_id(0x0407), Lang::En);
    assert_eq!(Lang::from_windows_id(0x0409), Lang::En);
}

/// An Italian Windows starts in Italian, whichever country it is set to, and
/// the stored id selects it on any machine.
#[test]
fn an_italian_windows_is_italian() {
    // 0x0410 it-IT, 0x0810 it-CH.
    for id in [0x0410u16, 0x0810] {
        assert_eq!(Lang::from_windows_id(id), Lang::It, "U+{id:04X}");
    }
    assert_eq!(Lang::resolve("it"), Lang::It);
    assert_eq!(Lang::from_id("IT-it"), Some(Lang::It));
    assert_eq!(Lang::It.label(), "Italiano");
}

/// A Traditional Chinese Windows starts in English, but picking Simplified in
/// the picker has to work: the exclusion is only about the system default.
#[test]
fn a_traditional_user_can_still_pick_simplified() {
    // 0x0404 is zh-TW: the system default is English.
    assert_eq!(Lang::from_windows_id(0x0404), Lang::En);

    // Choosing "zh-CN" in the picker is an explicit id, not a Windows lookup,
    // so the exclusion does not apply and Simplified is selected.
    assert_eq!(Lang::resolve("zh-CN"), Lang::ZhCn);

    // And "system" still means English for that machine.
    // (detect_system depends on the host, so the mapping is asserted directly.)
    assert_eq!(Lang::from_windows_id(0x0404), Lang::En);
    assert_eq!(Lang::from_windows_id(0x0C04), Lang::En);
}

/// The copy carries the English report under the localised one; an English
/// report is copied once.
#[test]
fn a_bilingual_report_copies_both_and_displays_english() {
    let report = Bilingual {
        localised: "无法启动".to_string(),
        english: "could not start".to_string(),
    };
    assert_eq!(report.copy_text(), "无法启动\n\n---\n\ncould not start");
    assert_eq!(report.to_string(), "could not start");

    let english = Bilingual::untranslated("could not start".to_string());
    assert_eq!(english.copy_text(), "could not start");
    assert_eq!(english.to_string(), "could not start");
}

/// Writes a starter file for a new language to `target/new_language.rs`: every
/// key in order, its English wording as a comment, and an empty string to fill
/// in. It checks nothing, so it only runs when asked for:
///
///     cargo test write_translation_template -- --ignored
#[test]
#[ignore = "writes a starter file for a new translation"]
fn write_translation_template() {
    let mut out = String::from("//! <Language name>.\n\ncrate::i18n::translations! {\n");
    for &key in Tr::ALL {
        out.push_str(&format!(
            "    // {:?}\n    {} => \"\";\n",
            key.en(),
            key.key()
        ));
    }
    out.push_str("}\n");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("new_language.rs");
    std::fs::write(&path, out).expect("the target folder is writable");
    println!("wrote {}", path.display());
}
