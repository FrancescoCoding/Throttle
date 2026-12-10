//! Turns a failed WinDivert open into a report the user can act on.
//!
//! WinDivert reports Windows error 5 (access denied) both when the process is
//! not elevated and when something stops an elevated process from installing
//! or opening the driver, which is what endpoint security and driver policies
//! on managed computers do. The `windivert` crate labels that code "Running
//! without elevated access rights" either way, so the elevation is checked
//! here instead of being assumed.
//!
//! Error 2 (file not found) is just as loose. WinDivert.dll never looks for the
//! driver file itself: the code is usually whatever `StartService` returned. If a
//! `WinDivert` service is already registered, the DLL starts that one instead
//! of registering the file next to it, so a registration left behind by
//! another program (or by a copy of Throttle that has since been moved or
//! deleted) fails with "file not found" while the file sits right there.

use std::path::{Path, PathBuf};

use windivert::error::{WinDivertError, WinDivertOpenError};

use crate::i18n::{Bilingual, Lang, Tr, trf};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::w;

const DRIVER_FILE: &str = "WinDivert64.sys";
const DLL_FILE: &str = "WinDivert.dll";
/// Windows error 1275: the driver has been blocked from loading.
const ERROR_DRIVER_BLOCKED: i32 = 1275;

/// Build the full report for a failed open: what went wrong, what to do about
/// it, and the facts someone helping (an IT team, an issue report) will ask for.
///
/// The report comes in the interface language and in English. The window
/// shows the first; "Copy details" carries both and `throttle.log` the
/// English, since those two end up in issue reports where the reader may not
/// read the interface language.
pub fn open_failure(err: &WinDivertError) -> Bilingual {
    let lang = Lang::current();
    let english = open_failure_in(err, Lang::En);
    if lang == Lang::En {
        return Bilingual::untranslated(english);
    }
    Bilingual {
        localised: open_failure_in(err, lang),
        english,
    }
}

/// [`open_failure`] in an explicit language.
pub fn open_failure_in(err: &WinDivertError, lang: Lang) -> String {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let present = |file: &str| dir.as_ref().map(|d| d.join(file).exists());
    let own = dir.as_ref().map(|d| d.join(DRIVER_FILE));
    let registered = registered_driver().map(|path| Registered {
        exists: path.exists(),
        elsewhere: own.as_ref().is_some_and(|own| !same_path(own, &path)),
        path,
    });
    report(
        err,
        is_elevated(),
        present(DRIVER_FILE),
        present(DLL_FILE),
        dir.as_deref(),
        registered.as_ref(),
        lang,
    )
}

/// The driver file an existing `WinDivert` service registration points at.
struct Registered {
    path: PathBuf,
    exists: bool,
    /// Points somewhere other than the driver file next to this exe. A failed
    /// start leaves a registration for our own folder behind (WinDivert only
    /// removes it after a successful start), and that one is not stale: it
    /// works again as soon as the file is back.
    elsewhere: bool,
}

/// Windows paths compare case insensitively.
fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

fn report(
    err: &WinDivertError,
    elevated: Option<bool>,
    driver_present: Option<bool>,
    dll_present: Option<bool>,
    dir: Option<&Path>,
    registered: Option<&Registered>,
    lang: Lang,
) -> String {
    let folder = dir
        .map(|d| d.display().to_string())
        .unwrap_or_else(|| Tr::DiagUnknown.text_in(lang).to_string());
    let registered_line = match registered {
        Some(r) => format!("{} ({})", r.path.display(), found(Some(r.exists), lang)),
        None => Tr::DiagNone.text_in(lang).to_string(),
    };
    // The field names are translated; the values (paths, error codes, the two
    // driver file names) are not, and neither are the shell commands quoted in
    // the explanation, so they stay copy-pasteable.
    format!(
        "{}\n\n{}\n{}\n{}\n{}\n{}\n{}",
        explain(err, elevated, driver_present, registered, lang),
        trf!(DiagFieldError, lang: lang, error = format!("{err:?}")),
        trf!(
            DiagFieldElevated,
            lang: lang,
            value = yes_no(elevated, lang)
        ),
        trf!(
            DiagFieldDriverFile,
            lang: lang,
            file = DRIVER_FILE,
            value = found(driver_present, lang)
        ),
        trf!(
            DiagFieldDriverFile,
            lang: lang,
            file = DLL_FILE,
            value = found(dll_present, lang)
        ),
        trf!(DiagFieldFolder, lang: lang, value = folder),
        trf!(DiagFieldRegistered, lang: lang, value = registered_line),
    )
}

/// The human explanation for an open error, given whether the process is
/// really elevated, whether the driver file is next to the exe, and what an
/// existing driver registration points at.
fn explain(
    err: &WinDivertError,
    elevated: Option<bool>,
    driver_present: Option<bool>,
    registered: Option<&Registered>,
    lang: Lang,
) -> String {
    let open = match err {
        WinDivertError::Open(open) => open,
        // The crate maps "driver blocked" to the wrong code (1257), so the
        // real one arrives as a plain OS error.
        WinDivertError::IOError(e) if e.raw_os_error() == Some(ERROR_DRIVER_BLOCKED) => {
            return trf!(DiagBlockedDriver, lang: lang, driver = DRIVER_FILE);
        }
        _ => {
            return trf!(DiagOpenFailed, lang: lang, error = err);
        }
    };
    match open {
        WinDivertOpenError::AccessDenied if elevated == Some(true) => {
            trf!(DiagAccessDeniedElevated, lang: lang, driver = DRIVER_FILE)
        }
        // The quoted command must survive translation untouched: the user
        // copies it into a Command Prompt.
        WinDivertOpenError::AccessDenied => Tr::DiagNotElevated.text_in(lang).to_string(),
        WinDivertOpenError::MissingSYS if registered.is_some_and(|r| r.elsewhere && !r.exists) => {
            trf!(
                DiagStaleRegistration,
                lang: lang,
                path = registered
                    .map(|r| r.path.display().to_string())
                    .unwrap_or_default()
            )
        }
        // Seen with Bitdefender: the service is registered, its registry key
        // is gone a moment later, and StartService fails with "file not
        // found". Deleting the registration does not help, it is recreated
        // and removed again on the next start.
        WinDivertOpenError::MissingSYS if driver_present == Some(true) => {
            trf!(DiagDriverPresent, lang: lang, driver = DRIVER_FILE)
        }
        WinDivertOpenError::MissingSYS => trf!(DiagDriverMissing, lang: lang, driver = DRIVER_FILE),
        WinDivertOpenError::InvalidImageHash => {
            trf!(DiagBadSignature, lang: lang, driver = DRIVER_FILE)
        }
        WinDivertOpenError::IncompatibleVersion => {
            Tr::DiagVersionConflict.text_in(lang).to_string()
        }
        WinDivertOpenError::BaseFilteringEngineDisabled => {
            Tr::DiagBfeDisabled.text_in(lang).to_string()
        }
        other => trf!(DiagOpenFailed, lang: lang, error = other),
    }
}

fn yes_no(value: Option<bool>, lang: Lang) -> &'static str {
    match value {
        Some(true) => Tr::DiagYes.text_in(lang),
        Some(false) => Tr::DiagNo.text_in(lang),
        None => Tr::DiagUnknown.text_in(lang),
    }
}

fn found(value: Option<bool>, lang: Lang) -> &'static str {
    match value {
        Some(true) => Tr::DiagFound.text_in(lang),
        Some(false) => Tr::DiagMissing.text_in(lang),
        None => Tr::DiagUnknown.text_in(lang),
    }
}

/// The image path of an already registered `WinDivert` service, if there is
/// one. WinDivert.dll starts an existing registration as it is, wherever it
/// points.
fn registered_driver() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let mut bytes = size_of_val(&buf) as u32;
    // SAFETY: the buffer outlives the call and `bytes` holds its size in bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SYSTEM\CurrentControlSet\Services\WinDivert"),
            w!("ImagePath"),
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    status.ok().ok()?;
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    image_path(&String::from_utf16_lossy(&buf[..len]))
}

/// Turn a service image path (`\??\C:\dir\WinDivert64.sys`) into a file path.
fn image_path(raw: &str) -> Option<PathBuf> {
    let path = raw.trim().trim_matches('"');
    let path = path.strip_prefix(r"\??\").unwrap_or(path);
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// Whether this process holds an elevated token. `None` if Windows would not
/// say.
fn is_elevated() -> Option<bool> {
    // SAFETY: the token handle is only used while open and is closed before
    // returning; the buffer passed to GetTokenInformation matches its length.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut elevation = TOKEN_ELEVATION::default();
        let mut returned = 0u32;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        let _ = CloseHandle(token);
        result.ok()?;
        Some(elevation.TokenIsElevated != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The report is shown in the language the UI is in, so the tests pin
    /// English and assert on its wording; a translation that broke a sentence
    /// would otherwise pass unnoticed.
    const EN: Lang = Lang::En;

    fn denied() -> WinDivertError {
        WinDivertError::Open(WinDivertOpenError::AccessDenied)
    }

    #[test]
    fn access_denied_while_elevated_blames_a_block_not_the_user() {
        let text = explain(&denied(), Some(true), Some(true), None, EN);
        assert!(text.contains("even though"));
        assert!(text.contains("IT team"));
        assert!(!text.contains("is not running as Administrator"));
    }

    #[test]
    fn access_denied_without_elevation_asks_for_administrator() {
        for elevated in [Some(false), None] {
            let text = explain(&denied(), elevated, Some(true), None, EN);
            assert!(text.contains("is not running as Administrator"));
        }
    }

    #[test]
    fn report_lists_the_facts() {
        let text = report(
            &denied(),
            Some(true),
            Some(false),
            Some(true),
            Some(Path::new(r"C:\Apps\Throttle")),
            None,
            EN,
        );
        assert!(text.contains("WinDivert error: Open(AccessDenied)"));
        assert!(text.contains("Running as Administrator: yes"));
        assert!(text.contains("WinDivert64.sys: missing"));
        assert!(text.contains("WinDivert.dll: found"));
        assert!(text.contains(r"Folder: C:\Apps\Throttle"));
        assert!(text.contains("Registered driver: none"));
    }

    fn missing_sys() -> WinDivertError {
        WinDivertError::Open(WinDivertOpenError::MissingSYS)
    }

    #[test]
    fn missing_driver_file_asks_to_extract_the_zip() {
        let text = explain(&missing_sys(), Some(true), Some(false), None, EN);
        assert!(text.contains("was not found next to throttle.exe"));
    }

    #[test]
    fn file_not_found_with_the_file_present_does_not_claim_it_is_missing() {
        let text = explain(&missing_sys(), Some(true), Some(true), None, EN);
        assert!(text.contains("is next to throttle.exe"));
        assert!(!text.contains("was not found"));
        // Deleting the registration does not fix a blocked driver.
        assert!(text.contains("security software"));
        assert!(!text.contains("sc delete"));
    }

    #[test]
    fn driver_blocked_code_is_explained() {
        let err = WinDivertError::IOError(std::io::Error::from_raw_os_error(1275));
        let text = explain(&err, Some(true), Some(true), None, EN);
        assert!(text.contains("blocked WinDivert64.sys from loading"));
    }

    #[test]
    fn stale_registration_is_named_with_its_fix() {
        let stale = Registered {
            path: PathBuf::from(r"D:\Old\WinDivert64.sys"),
            exists: false,
            elsewhere: true,
        };
        let text = explain(&missing_sys(), Some(true), Some(true), Some(&stale), EN);
        assert!(text.contains(r"D:\Old\WinDivert64.sys"));
        assert!(text.contains("sc delete WinDivert"));
        let text = report(
            &missing_sys(),
            Some(true),
            Some(true),
            Some(true),
            None,
            Some(&stale),
            EN,
        );
        assert!(text.contains(r"Registered driver: D:\Old\WinDivert64.sys (missing)"));
    }

    #[test]
    fn registration_left_by_our_own_failed_start_is_not_stale() {
        // A first start without the driver file leaves a registration for
        // this folder behind; the advice is still to restore the file.
        let own = Registered {
            path: PathBuf::from(r"C:\Apps\Throttle\WinDivert64.sys"),
            exists: false,
            elsewhere: false,
        };
        let text = explain(&missing_sys(), Some(true), Some(false), Some(&own), EN);
        assert!(text.contains("was not found next to throttle.exe"));
        assert!(!text.contains("sc delete"));
    }

    /// The Chinese report has to keep the two things the user needs to act on:
    /// the driver file name and the command to copy.
    #[test]
    fn the_chinese_report_keeps_the_facts_and_the_command() {
        let stale = Registered {
            path: PathBuf::from(r"D:\Old\WinDivert64.sys"),
            exists: false,
            elsewhere: true,
        };
        let text = report(
            &missing_sys(),
            Some(true),
            Some(true),
            Some(true),
            None,
            Some(&stale),
            Lang::ZhCn,
        );
        // Names and paths are never translated.
        assert!(text.contains("WinDivert64.sys"));
        assert!(text.contains("WinDivert.dll"));
        assert!(text.contains(r"D:\Old\WinDivert64.sys"));
        // Nor is the command the user copies.
        assert!(text.contains("sc delete WinDivert"));
        // The field names are.
        assert!(text.contains("以管理员身份运行"));
        assert!(text.contains("已注册的驱动"));
    }

    /// `backend::start` wraps the report with `anyhow!`, and `main` gets it
    /// back with `downcast` to show the localised text. The log prints the
    /// error, which has to come out in English.
    #[test]
    fn the_report_survives_anyhow_and_logs_in_english() {
        let report = Bilingual {
            localised: "无法打开 WinDivert 驱动".to_string(),
            english: "Could not open the WinDivert driver".to_string(),
        };
        let err = anyhow::anyhow!(report.clone());
        assert_eq!(format!("{err:#}"), "Could not open the WinDivert driver");
        assert_eq!(err.downcast::<Bilingual>().ok(), Some(report));
    }

    #[test]
    fn same_path_ignores_case() {
        assert!(same_path(
            Path::new(r"C:\Apps\Throttle\WinDivert64.sys"),
            Path::new(r"c:\apps\throttle\windivert64.sys"),
        ));
        assert!(!same_path(
            Path::new(r"C:\A\x.sys"),
            Path::new(r"C:\B\x.sys")
        ));
    }

    #[test]
    fn image_path_strips_the_nt_prefix() {
        assert_eq!(
            image_path(r"\??\C:\Apps\Throttle\WinDivert64.sys"),
            Some(PathBuf::from(r"C:\Apps\Throttle\WinDivert64.sys"))
        );
        assert_eq!(image_path(""), None);
    }
}
