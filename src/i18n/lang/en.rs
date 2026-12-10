//! English, and the list of keys every other language translates.
//!
//! This file owns the keys: `strings!` turns each line into a variant of
//! [`Tr`], so a key exists once it is written here. Ordering follows the UI:
//! the menus first, then the windows, then the modules that are not `gui`.
//! Grouping comments mark the sections, and every language file repeats them
//! in the same order.
//!
//! # Adding a key
//!
//! Add a line here. Every other language shows this wording until its own
//! file has the key, so a new string can go in before its translations exist.
//! A language marked `complete` then fails the completeness test until its
//! file catches up; one that is not is only reported.
//!
//! Rules for a new entry:
//!  * Placeholders are `{named}`, never `{}`: Chinese reorders sentences, so a
//!    positional placeholder would land on the wrong value.
//!  * `\u{2026}` for the ellipsis, matching the rest of the code base.
//!  * Terms of art stay English: WinDivert, Throttle, PID, GitHub, Windows.
//!  * Text that depends on a count is a pair of keys ending in `One` and
//!    `Other`, read through [`crate::i18n::count_text`].

crate::i18n::strings! {
    // -----------------------------------------------------------------
    // Common, reused across windows
    // -----------------------------------------------------------------
    CommonClose => "Close";
    CommonCancel => "Cancel";
    CommonEdit => "Edit";
    CommonDismiss => "Dismiss";
    CommonApply => "Apply";

    // -----------------------------------------------------------------
    // Menu bar: File
    // -----------------------------------------------------------------
    MenuFile => "File";
    MenuFileImportTheme => "Import theme\u{2026}";
    MenuFileRules => "Open rules file";
    MenuFileLog => "Open log file";
    MenuFileData => "Open data folder";
    MenuFileExit => "Exit";

    // Menu bar: Settings
    MenuSettings => "Settings";
    SetMinimizeToTray => "Minimise to tray";
    SetMinimizeToTrayHint => "Minimising hides Throttle to the tray instead of the taskbar.";
    SetCloseToTray => "Close to tray";
    SetCloseToTrayHint => "The X button hides Throttle to the tray. File > Exit still quits.";
    SetStartMinimized => "Start minimised";
    SetStartMinimizedHint => "Open in the tray instead of a window.";
    SetAutostart => "Launch at startup";
    SetAutostartHint => "Start Throttle in the tray when you sign in to Windows.";
    SetTrayUnavailable => "The system tray is unavailable.";

    // Menu bar: Themes
    MenuThemes => "Themes";
    ThemesEditor => "Editor";
    ThemesDark => "Dark";
    ThemesLight => "Light";
    ThemesImported => "Imported";
    ThemesRemove => "Remove";
    ThemesSurprise => "Surprise me";
    ThemesCustomise => "Customise\u{2026}";

    // Menu bar: View
    MenuView => "View";
    ViewColumns => "Columns";
    ViewPlot => "Plot";
    ViewAlwaysOnTop => "Always on top";
    ViewCompact => "Compact (hide header plot)";
    ViewFilterBox => "Filter box";
    PlotFill => "Filled area";
    PlotLineWidth => "Line width";
    PlotHistory => "Header plot history";
    PlotHistory1Min => "1 minute";
    PlotHistory2Min => "2 minutes";
    PlotHistory5Min => "5 minutes";
    PlotHistory10Min => "10 minutes";
    PlotResetView => "Reset view";

    // Menu bar: Help
    MenuHelp => "Help";
    MenuHelpDocs => "Documentation";
    MenuHelpIssue => "Report issue";
    MenuHelpUpdate => "Update available: v{version}\u{2026}";
    MenuHelpCheckUpdate => "Check for updates\u{2026}";
    MenuHelpLicense => "View license";
    MenuHelpNotices => "Third party notices";
    MenuHelpCoffee => "Buy me a coffee";
    MenuHelpReleases => "Releases";
    MenuHelpAbout => "About Throttle";

    // -----------------------------------------------------------------
    // Process table and detail panel
    // -----------------------------------------------------------------
    ColProcess => "Process";
    // The two synthetic rows. The keys behind them stay "<unknown>" and
    // "system": they are what rules.json stores and what the backend compares.
    RowUnknown => "Unknown";
    RowSystem => "System";
    ColFlows => "Flows";
    ColDown => "Down";
    ColUp => "Up";
    ColTotalDown => "Total down";
    ColTotalUp => "Total up";
    ColRule => "Rule";
    FilterPlaceholder => "Filter processes (Ctrl+F)";
    FilterClear => "Clear";
    FilterActive => "Active";
    FilterActiveHint => "Only processes moving data right now";
    FilterCount => "{shown} of {total}";
    DetailEmpty => "Select a process to see details";
    DetailPid => "PID";
    DetailFlows => "Flows";
    DetailDownload => "Download";
    DetailUpload => "Upload";
    DetailTotalDown => "Total down";
    DetailTotalUp => "Total up";
    DetailRule => "Rule";
    DetailHistory => "History (per second)";
    DetailPlotResetHint => "Double click the plot to reset the view";
    DetailPlotUsageHint => "Scroll to zoom the time axis, drag to pan, double click to reset, right click for options";
    OpenFolder => "Open {folder}";

    // Rate and total columns
    TotalDown => "Down {rate}";
    TotalUp => "Up {rate}";
    ProcessCountOne => "{count} process";
    ProcessCountOther => "{count} processes";
    RateDownShort => "Dn {rate}";
    RateUpShort => "Up {rate}";
    RuleBlocked => "BLOCKED";
    RuleOff => "Off: {summary}";

    // -----------------------------------------------------------------
    // Right-click menu on a process
    // -----------------------------------------------------------------
    CtxUnattributed => "Unattributed traffic cannot be limited";
    CtxSystemWarning => "Kernel traffic: includes VPN tunnels, network shares and Windows Update";
    CtxSetDownLimit => "Set download limit\u{2026}";
    CtxSetUpLimit => "Set upload limit\u{2026}";
    CtxBlock => "Block";
    CtxUnblock => "Unblock";
    CtxWhenFinished => "When transfer finishes\u{2026}";
    CtxEditPower => "Edit power action\u{2026}";
    CtxCancelPower => "Cancel power action";
    CtxDisableRule => "Disable rule";
    CtxEnableRule => "Enable rule";
    CtxRemoveRule => "Remove rule";

    // -----------------------------------------------------------------
    // Set limit dialog
    // -----------------------------------------------------------------
    LimitTitleDownload => "Set download limit";
    LimitTitleUpload => "Set upload limit";
    LimitProcess => "Process: {name}";
    LimitHint => "Leave empty for unlimited.";
    LimitPlaceholder => "e.g. 2";
    LimitBadNumber => "Enter a plain number, e.g. 2 or 0.5";

    // -----------------------------------------------------------------
    // When-transfer-finishes dialog and its banner
    // -----------------------------------------------------------------
    FinishTitle => "When transfer finishes";
    FinishStart => "Start";
    FinishUpdate => "Update";
    FinishProcess => "Process: {name}";
    FinishExperimental => "Experimental";
    FinishExperimentalHint => "New and lightly tested. A long connection outage can look like a finished transfer.";
    FinishAction => "Action";
    FinishWatch => "Watch";
    FinishWatchUploadHint => "Upload never goes quiet for a client that keeps seeding, so the action would never run.";
    FinishThreshold => "Finished when it stays below";
    FinishFor => "for";
    FinishMinute => "minute";
    FinishMinutes => "minutes";
    FinishForce => "Force apps to close";
    FinishForceHint => "Without this, an app with unsaved work can hold the shutdown up. With it, that work is lost.";
    FinishHowItWorks => "Watching starts once the process has stayed above that rate for {secs} seconds. The bar at the top shows the time left and a Cancel button, and Throttle comes back on screen near the end.";
    FinishReplaces => "Replaces the watch on {name}.";
    FinishThresholdError => "Enter a rate above zero, e.g. 100";
    FinishFailed => "Power action failed: {error}";
    FinishBannerDownload => "{action} when {name} finishes downloading: {status}";
    FinishBannerUpload => "{action} when {name} finishes uploading: {status}";
    FinishBannerBoth => "{action} when {name} finishes transferring: {status}";
    FinishBannerDetail => "(below {rate} for {minutes} min)";

    // -----------------------------------------------------------------
    // Appearance (Customise window)
    // -----------------------------------------------------------------
    CsTitle => "Customise";
    CsCorners => "Corners";
    CsCornersHint => "How rounded buttons, menus and windows are.";
    CsCornerNone => "Square";
    CsCornerSubtle => "Subtle";
    CsCornerRound => "Round";
    CsCornerPill => "Pill";
    CsDensity => "Density";
    CsDensityHint => "Spacing between widgets and the height of table rows.";
    CsDensityCompact => "Compact";
    CsDensityNormal => "Normal";
    CsDensitySpacious => "Spacious";
    CsScale => "Scale";
    CsScaleHint => "Size of everything in the window.";
    CsScaleHint2 => "Ctrl + and Ctrl - also zoom; the setting is remembered.";
    CsFont => "Font";
    CsFontHint => "The typeface used for the whole window.";
    CsFontDefault => "Default";
    CsFontMonospace => "Monospace";
    CsLanguage => "Language";
    CsLanguageHint => "The language of the interface. Takes effect at once.";
    CsLanguageSystem => "Follow Windows";
    CsDetails => "Details";
    CsShadows => "Shadows";
    CsShadowsHint => "Drop shadows under menus, popups and windows.";
    CsStripes => "Table stripes";
    CsStripesHint => "Shade every other row of the process table.";
    CsButtonFrames => "Button frames";
    CsButtonFramesHint => "Draw a frame around buttons; off shows flat text buttons.";
    CsMonoNumbers => "Monospace numbers";
    CsMonoNumbersHint => "Line up the rate and total columns in a fixed width font.";
    CsAccents => "Accents";
    CsCustomAccents => "Custom accents";
    CsCustomAccentsHint => "Pick your own download, upload and blocked colours.";
    CsAccentDownload => "Download";
    CsAccentUpload => "Upload";
    CsAccentBlocked => "Blocked";
    CsReset => "Reset to defaults";
    CsResetHint => "Go back to the stock look.";

    // -----------------------------------------------------------------
    // Finish watch: directions, actions, status
    // -----------------------------------------------------------------
    TrDownload => "Download";
    TrUpload => "Upload";
    TrBoth => "Download and upload";
    ActShutdown => "Shut down";
    ActSleep => "Sleep";
    ActHibernate => "Hibernate";
    StatusWaitingDownload => "waiting for the download to start";
    StatusWaitingUpload => "waiting for the upload to start";
    StatusWaitingBoth => "waiting for the transfer to start";
    StatusDownloading => "downloading";
    StatusUploading => "uploading";
    StatusTransferring => "transferring";
    StatusQuietShutdown => "quiet, shutting down in {time}";
    StatusQuietSleep => "quiet, going to sleep in {time}";
    StatusQuietHibernate => "quiet, hibernating in {time}";

    // -----------------------------------------------------------------
    // Tray
    // -----------------------------------------------------------------
    TrayShow => "Show Throttle";
    TrayExit => "Exit";
    TrayMoreRulesOne => "{count} more in the window";
    TrayMoreRulesOther => "{count} more in the window";
    TrayRuleLabel => "{name}: {summary}";
    TrayTooltip => "Throttle\nDown {down}\nUp {up}";

    // -----------------------------------------------------------------
    // Bundled theme names (the palette names themselves stay as they are)
    // -----------------------------------------------------------------
    ThemeSystem => "Default (follow system)";
    ThemeLight => "Light";
    ThemeDark => "Dark";

    // -----------------------------------------------------------------
    // Updates
    // -----------------------------------------------------------------
    UpdateAvailable => "Throttle v{version} is available (you have v{current}).";
    UpdateDownloading => "Downloading update\u{2026}";
    UpdateFailed => "Update failed: {error}";
    UpdateInstall => "Update and restart";
    UpdateNotes => "Release notes";
    UpdateDownload => "Download";
    UpdateSpawnError => "could not start the new version: {error}";
    UpdateAutostartError => "Could not update the startup task: {error}";

    // -----------------------------------------------------------------
    // About
    // -----------------------------------------------------------------
    AboutTitle => "About Throttle";
    AboutVersion => "Version {version}";
    AboutDriver => "Packet driver";
    AboutDriverVersion => "WinDivert {version}";
    AboutToolkit => "UI toolkit";
    AboutLicense => "License";
    AboutDataFolder => "Data folder";
    AboutCopyright => "Copyright \u{a9} 2026 Francesco Gruosso";

    // -----------------------------------------------------------------
    // Import failure and the backend error window
    // -----------------------------------------------------------------
    ImportFailedTitle => "Import failed";
    ImportFailedBody => "The colour theme could not be imported.";
    ErrorTitle => "Throttle could not start";
    ErrorBody => "Throttle could not open WinDivert, the network driver it uses to measure and limit traffic. The details below say why.";
    ErrorDetails => "Details:";
    ErrorCopy => "Copy details";

    // -----------------------------------------------------------------
    // Driver failure report (backend::diagnose)
    // -----------------------------------------------------------------
    DiagBlockedDriver => "Windows blocked {driver} from loading. Security software or a driver policy on this computer does not allow it, or this is a virtual machine that cannot load drivers. Check your antivirus history for WinDivert. On a work or managed computer, ask your IT team to allow the driver.";
    DiagOpenFailed => "Could not open the WinDivert driver: {error}.";
    DiagAccessDeniedElevated => "Windows denied access to the WinDivert driver even though Throttle is running as Administrator. On a work or managed computer this usually means security software or a driver policy is blocking {driver}. Check your antivirus history for a blocked or quarantined file, and ask your IT team to allow the driver.";
    DiagNotElevated => "Throttle is not running as Administrator. Right click throttle.exe and choose \"Run as administrator\".";
    DiagStaleRegistration => "Windows already has a WinDivert driver registered, and it points at a file that no longer exists: {path}. An earlier start of Throttle from another folder (for example straight from inside the zip), or another program that uses WinDivert, left it behind. Open a Command Prompt as administrator, run \"sc delete WinDivert\", then start Throttle again.";
    DiagDriverPresent => "{driver} is next to throttle.exe, but Windows could not start the driver. The usual cause is security software blocking the driver or removing its registration. Bitdefender is known to do this, and its folder exceptions do not prevent it. Check your antivirus history for WinDivert. Also make sure the Throttle folder is on a local disk (not a network drive or a cloud synced folder), then restart Windows and try again.";
    DiagDriverMissing => "{driver} was not found next to throttle.exe. Extract the whole zip into one folder. If the file disappears again, your antivirus is removing it.";
    DiagBadSignature => "Windows rejected the digital signature of {driver}. Download Throttle again in case the file is damaged. A driver signing policy on this computer can also cause this.";
    DiagVersionConflict => "Another program has already loaded a different version of the WinDivert driver. Close that program or restart Windows, then try again.";
    DiagBfeDisabled => "The Windows service \"Base Filtering Engine\" is disabled. Throttle needs it: enable and start it in services.msc, then try again.";
    DiagFieldError => "WinDivert error: {error}";
    DiagFieldElevated => "Running as Administrator: {value}";
    DiagFieldDriverFile => "{file}: {value}";
    DiagFieldFolder => "Folder: {value}";
    DiagFieldRegistered => "Registered driver: {value}";
    DiagYes => "yes";
    DiagNo => "no";
    DiagUnknown => "unknown";
    DiagFound => "found";
    DiagMissing => "missing";
    DiagNone => "none";
}
