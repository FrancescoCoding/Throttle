//! Tests for the string table and the lookup macros.
//!
//! Nothing here reads the process-wide language through a UI: a test that
//! asserts on tr! sets the language first and restores it afterwards, or
//! uses Tr::text_in with an explicit one.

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

/// Wording that is deliberately the same in both languages: product and
/// format names, and terms the UI shows in their original form.
const SAME_IN_BOTH: &[&str] = &[
    "Throttle",
    "WinDivert",
    "PID",
    "GitHub",
    "Windows",
    // Product name plus a version number is the same in both languages.
    "WinDivert {version}",
];

/// A key that *has* a Chinese column must say something different from the
/// English one, unless it is a proper noun.
///
/// Keys with no Chinese column are skipped on purpose: the fallback returns the
/// English text for them, so the two are identical by design and a new
/// English-only string must not fail here. `report_keys_missing_a_translation`
/// is where those show up.
#[test]
fn a_translated_key_reads_differently_from_english() {
    for &key in Tr::ALL {
        if !key.has_translation(Lang::ZhCn) {
            continue;
        }
        let zh = key.text_in(Lang::ZhCn);
        assert!(
            !zh.trim().is_empty(),
            "{} has an empty Chinese column",
            key.key()
        );
        if key.en() == zh {
            assert!(
                SAME_IN_BOTH.contains(&zh),
                "{} has a Chinese column identical to the English and is not a known proper noun: {zh:?}",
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
                "{} has a positional placeholder",
                key.key()
            );
            for name in placeholders(text) {
                assert!(
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                    "{} has a malformed placeholder {{{name}}}",
                    key.key()
                );
            }
        }
    }
}

#[test]
fn key_names_are_unique() {
    let names: BTreeSet<&str> = Tr::ALL.iter().map(|k| k.key()).collect();
    assert_eq!(
        names.len(),
        Tr::ALL.len(),
        "duplicate key names in the table"
    );
}

#[test]
fn the_table_is_not_empty() {
    assert!(Tr::ALL.len() > 100, "only {} keys", Tr::ALL.len());
}

#[test]
fn language_ids_round_trip() {
    for &lang in Lang::ALL {
        assert_eq!(Lang::from_id(lang.id()), Some(lang));
    }
    // Tolerated spellings, and a value we do not know.
    assert_eq!(Lang::from_id("ZH-CN"), Some(Lang::ZhCn));
    assert_eq!(Lang::from_id(" zh "), Some(Lang::ZhCn));
    assert_eq!(Lang::from_id("en-US"), Some(Lang::En));
    assert_eq!(Lang::from_id("klingon"), None);
}

/// Each language names itself in its own script, so the picker is readable
/// whatever the current language is.
#[test]
fn languages_name_themselves() {
    assert_eq!(Lang::En.label(), "English");
    assert_eq!(Lang::ZhCn.label(), "简体中文");
}

/// The only test that needs the process-wide language, so it takes the lock.
#[test]
fn switching_language_changes_the_wording() {
    let _guard = global_language_lock();
    let previous = Lang::current();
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
// Fallback: a missing translation must not break the interface
// ---------------------------------------------------------------------------

/// The case the maintainer asked for: a string with English only must still
/// render, in every language, using the English wording.
#[test]
fn a_language_without_a_column_falls_back_to_english() {
    // One key, English only, exactly how a newly added string looks before
    // its translations are written.
    static PARTIAL: &[(Lang, &str)] = &[(Lang::En, "Only English")];

    assert_eq!(lookup(PARTIAL, Lang::En), "Only English");
    assert_eq!(
        lookup(PARTIAL, Lang::ZhCn),
        "Only English",
        "a language with no column must fall back, not show nothing"
    );
}

/// A key with both columns still resolves to the right one.
#[test]
fn a_translated_key_uses_its_own_column() {
    static BOTH: &[(Lang, &str)] = &[(Lang::En, "File"), (Lang::ZhCn, "文件")];
    assert_eq!(lookup(BOTH, Lang::En), "File");
    assert_eq!(lookup(BOTH, Lang::ZhCn), "文件");
}

/// A column in a later position is found: languages are matched by variant,
/// never by their order in the table.
#[test]
fn columns_are_matched_by_language_not_position() {
    static REVERSED: &[(Lang, &str)] = &[(Lang::ZhCn, "文件"), (Lang::En, "File")];
    assert_eq!(lookup(REVERSED, Lang::En), "File");
    assert_eq!(lookup(REVERSED, Lang::ZhCn), "文件");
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

/// What is still untranslated, as a report rather than a failure.
///
/// English fallback exists so a new string can be added without also writing
/// every translation; this test says which ones are missing.
#[test]
fn report_keys_missing_a_translation() {
    let mut missing: Vec<&'static str> = Vec::new();
    for &key in Tr::ALL {
        for &lang in Lang::ALL {
            if lang != Lang::En && !key.has_translation(lang) {
                missing.push(key.key());
            }
        }
    }
    // Deliberately not an assertion: a missing translation falls back to
    // English, so adding a string must not break the build. Run with
    // `--nocapture` to see the list.
    if !missing.is_empty() {
        eprintln!(
            "{} key(s) have no translation yet: {:?}",
            missing.len(),
            missing
        );
    }
}
/// `Lang::ALL` and `LANGS` are two views of the same list; a language added to
/// one and not the other would give a variant with no id or no picker row.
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
    Lang::set(Lang::ZhCn);

    let from_worker = std::thread::spawn(|| tr!(MenuFile)).join().unwrap();
    assert_eq!(
        from_worker, "文件",
        "the backend would show its rows in English under a Chinese interface"
    );

    Lang::set(previous);
}

/// A language added to `LANGS` and to `Lang::ALL` but forgotten in the
/// atomic's encoding would compile, pass every other test, show as selected in
/// the picker, and leave the interface in English. This walks the round trip.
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
    // 0x0410 is Italian, which no row claims yet.
    assert_eq!(Lang::from_windows_id(0x0410), Lang::En);
    assert_eq!(Lang::from_windows_id(0x0409), Lang::En);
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
