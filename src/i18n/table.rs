//! The string table: one line per key, the translations beside it.
//!
//! Ordering follows the UI: the menus first, then the windows, then the
//! modules that are not `gui`. Grouping comments mark the sections.
//!
//! # Adding a language
//!
//! Add a variant to [`crate::i18n::Lang`], then add one column here with the
//! new variant name as the label. Nothing else has to change: the macro turns
//! each column into an entry of a per-key slice and `Tr::ALL` is generated
//! from the keys, so a third language costs one column and one enum variant.
//!
//! ```text
//! MenuFile => En: "File", ZhCn: "文件", It: "File";
//! ```
//!
//! # Adding a key
//!
//! Add a line with at least English. Any language left out falls back to the
//! English wording, so a new string can go in before its translations exist:
//! the completeness test lists what is still missing instead of failing.
//!
//! Rules for a new entry:
//!  * Placeholders are `{named}`, never `{}`: Chinese reorders sentences, so a
//!    positional placeholder would land on the wrong value.
//!  * `\u{2026}` for the ellipsis, matching the rest of the code base.
//!  * Terms of art stay English: WinDivert, Throttle, PID, GitHub, Windows.
//!
//! The translator owns the wording, not this file's shape: every language
//! lives on the same line, so a reviewer sees them together.

crate::i18n::strings! {
    // -----------------------------------------------------------------
    // Common, reused across windows
    // -----------------------------------------------------------------
    CommonClose          => En: "Close"                                     , ZhCn: "关闭";
    CommonCancel         => En: "Cancel"                                    , ZhCn: "取消";
    CommonEdit           => En: "Edit"                                      , ZhCn: "编辑";
    CommonDismiss        => En: "Dismiss"                                   , ZhCn: "忽略";
    CommonApply          => En: "Apply"                                     , ZhCn: "应用";

    // -----------------------------------------------------------------
    // Menu bar: File
    // -----------------------------------------------------------------
    MenuFile             => En: "File"                                      , ZhCn: "文件";
    MenuFileImportTheme  => En: "Import theme\u{2026}"                      , ZhCn: "导入主题\u{2026}";
    MenuFileRules        => En: "Open rules file"                           , ZhCn: "打开规则文件";
    MenuFileLog          => En: "Open log file"                             , ZhCn: "打开日志文件";
    MenuFileData         => En: "Open data folder"                          , ZhCn: "打开数据文件夹";
    MenuFileExit         => En: "Exit"                                      , ZhCn: "退出";

    // Menu bar: Settings
    MenuSettings         => En: "Settings"                                  , ZhCn: "设置";
    SetMinimizeToTray    => En: "Minimise to tray"                          , ZhCn: "最小化到托盘";
    SetMinimizeToTrayHint => En: "Minimising hides Throttle to the tray instead of the taskbar.", ZhCn: "最小化时隐藏到托盘，而不是任务栏。";
    SetCloseToTray       => En: "Close to tray"                             , ZhCn: "关闭到托盘";
    SetCloseToTrayHint   => En: "The X button hides Throttle to the tray. File > Exit still quits.", ZhCn: "点 X 按钮时隐藏到托盘；文件 > 退出 才会真正关闭。";
    SetStartMinimized    => En: "Start minimised"                           , ZhCn: "启动时最小化";
    SetStartMinimizedHint => En: "Open in the tray instead of a window."     , ZhCn: "启动后直接进入托盘，不显示窗口。";
    SetAutostart         => En: "Launch at startup"                         , ZhCn: "开机自动启动";
    SetAutostartHint     => En: "Start Throttle in the tray when you sign in to Windows.", ZhCn: "登录 Windows 时在托盘中启动 Throttle。";
    SetTrayUnavailable   => En: "The system tray is unavailable."           , ZhCn: "系统托盘不可用。";

    // Menu bar: Themes
    MenuThemes           => En: "Themes"                                    , ZhCn: "主题";
    ThemesEditor         => En: "Editor"                                    , ZhCn: "编辑器";
    ThemesDark           => En: "Dark"                                      , ZhCn: "深色";
    ThemesLight          => En: "Light"                                     , ZhCn: "浅色";
    ThemesImported       => En: "Imported"                                  , ZhCn: "已导入";
    ThemesRemove         => En: "Remove"                                    , ZhCn: "移除";
    ThemesSurprise       => En: "Surprise me"                               , ZhCn: "随机一个";
    ThemesCustomise      => En: "Customise\u{2026}"                         , ZhCn: "自定义\u{2026}";

    // Menu bar: View
    MenuView             => En: "View"                                      , ZhCn: "视图";
    ViewColumns          => En: "Columns"                                   , ZhCn: "列";
    ViewPlot             => En: "Plot"                                      , ZhCn: "图表";
    ViewAlwaysOnTop      => En: "Always on top"                             , ZhCn: "总在最前";
    ViewCompact          => En: "Compact (hide header plot)"                , ZhCn: "紧凑模式（隐藏顶部图表）";
    ViewFilterBox        => En: "Filter box"                                , ZhCn: "过滤框";
    PlotFill             => En: "Filled area"                               , ZhCn: "填充面积";
    PlotLineWidth        => En: "Line width"                                , ZhCn: "线宽";
    PlotHistory          => En: "Header plot history"                       , ZhCn: "顶部图表时间范围";
    PlotHistory1Min      => En: "1 minute"                                , ZhCn: "1 分钟";
    PlotHistory2Min      => En: "2 minutes"                               , ZhCn: "2 分钟";
    PlotHistory5Min      => En: "5 minutes"                               , ZhCn: "5 分钟";
    PlotHistory10Min     => En: "10 minutes"                              , ZhCn: "10 分钟";
    PlotResetView        => En: "Reset view"                                , ZhCn: "重置视图";

    // Menu bar: Help
    MenuHelp             => En: "Help"                                      , ZhCn: "帮助";
    MenuHelpDocs         => En: "Documentation"                             , ZhCn: "文档";
    MenuHelpIssue        => En: "Report issue"                              , ZhCn: "反馈问题";
    MenuHelpUpdate       => En: "Update available: v{version}\u{2026}"      , ZhCn: "有可用更新：v{version}\u{2026}";
    MenuHelpCheckUpdate  => En: "Check for updates\u{2026}"                 , ZhCn: "检查更新\u{2026}";
    MenuHelpLicense      => En: "View license"                              , ZhCn: "查看许可证";
    MenuHelpNotices      => En: "Third party notices"                       , ZhCn: "第三方声明";
    MenuHelpCoffee       => En: "Buy me a coffee"                           , ZhCn: "请我喝杯咖啡";
    MenuHelpReleases     => En: "Releases"                               , ZhCn: "发行版";
    MenuHelpAbout        => En: "About Throttle"                            , ZhCn: "关于 Throttle";

    // -----------------------------------------------------------------
    // Process table and detail panel
    // -----------------------------------------------------------------
    ColProcess           => En: "Process"                                   , ZhCn: "进程";
    // The two synthetic rows. The keys behind them stay "<unknown>" and
    // "system": they are what rules.json stores and what the backend compares.
    RowUnknown           => En: "Unknown"                                   , ZhCn: "未知";
    RowSystem            => En: "System"                                    , ZhCn: "系统";
    ColFlows             => En: "Flows"                                     , ZhCn: "连接数";
    ColDown              => En: "Down"                                      , ZhCn: "下载";
    ColUp                => En: "Up"                                        , ZhCn: "上传";
    ColTotalDown         => En: "Total down"                                , ZhCn: "累计下载";
    ColTotalUp           => En: "Total up"                                  , ZhCn: "累计上传";
    ColRule              => En: "Rule"                                      , ZhCn: "规则";
    FilterPlaceholder    => En: "Filter processes (Ctrl+F)"                 , ZhCn: "筛选进程（Ctrl+F）";
    FilterClear          => En: "Clear"                                     , ZhCn: "清除";
    FilterActive         => En: "Active"                                    , ZhCn: "活跃";
    FilterActiveHint     => En: "Only processes moving data right now"      , ZhCn: "只显示当前有流量的进程";
    FilterCount          => En: "{shown} of {total}"                        , ZhCn: "{shown} / {total}";
    DetailEmpty          => En: "Select a process to see details"           , ZhCn: "选择一个进程查看详情";
    DetailPid            => En: "PID"                                       , ZhCn: "PID";
    DetailFlows          => En: "Flows"                                     , ZhCn: "连接数";
    DetailDownload       => En: "Download"                                  , ZhCn: "下载";
    DetailUpload         => En: "Upload"                                    , ZhCn: "上传";
    DetailTotalDown      => En: "Total down"                                , ZhCn: "累计下载";
    DetailTotalUp        => En: "Total up"                                  , ZhCn: "累计上传";
    DetailRule           => En: "Rule"                                      , ZhCn: "规则";
    DetailHistory        => En: "History (per second)"                      , ZhCn: "历史速率（每秒）";
    DetailPlotResetHint  => En: "Double click the plot to reset the view"   , ZhCn: "双击图表可重置视图";
    DetailPlotUsageHint  => En: "Scroll to zoom the time axis, drag to pan, double click to reset, right click for options", ZhCn: "滚轮缩放时间轴，拖动平移，双击重置，右键更多选项";
    OpenFolder           => En: "Open {folder}"                             , ZhCn: "打开 {folder}";

    // Rate and total columns
    TotalDown            => En: "Down {rate}"                               , ZhCn: "下载 {rate}";
    TotalUp              => En: "Up {rate}"                                 , ZhCn: "上传 {rate}";
    ProcessCount         => En: "{count} processes"                         , ZhCn: "{count} 个进程";
    RateDownShort        => En: "Dn {rate}"                                 , ZhCn: "下 {rate}";
    RateUpShort          => En: "Up {rate}"                                 , ZhCn: "上 {rate}";
    RuleBlocked          => En: "BLOCKED"                                   , ZhCn: "已封禁";
    RuleOff              => En: "Off: {summary}"                            , ZhCn: "已停用：{summary}";

    // -----------------------------------------------------------------
    // Right-click menu on a process
    // -----------------------------------------------------------------
    CtxUnattributed      => En: "Unattributed traffic cannot be limited"    , ZhCn: "无法归因的流量不能限速";
    CtxSystemWarning     => En: "Kernel traffic: includes VPN tunnels, network shares and Windows Update", ZhCn: "内核流量：包含 VPN 隧道、网络共享与 Windows 更新";
    CtxSetDownLimit      => En: "Set download limit\u{2026}"                , ZhCn: "设置下载限速\u{2026}";
    CtxSetUpLimit        => En: "Set upload limit\u{2026}"                  , ZhCn: "设置上传限速\u{2026}";
    CtxBlock             => En: "Block"                                     , ZhCn: "封禁";
    CtxUnblock           => En: "Unblock"                                   , ZhCn: "解除封禁";
    CtxWhenFinished      => En: "When transfer finishes\u{2026}"            , ZhCn: "传输完成后\u{2026}";
    CtxEditPower         => En: "Edit power action\u{2026}"                 , ZhCn: "编辑电源动作\u{2026}";
    CtxCancelPower       => En: "Cancel power action"                       , ZhCn: "取消电源动作";
    CtxDisableRule       => En: "Disable rule"                              , ZhCn: "停用规则";
    CtxEnableRule        => En: "Enable rule"                               , ZhCn: "启用规则";
    CtxRemoveRule        => En: "Remove rule"                               , ZhCn: "移除规则";

    // -----------------------------------------------------------------
    // Set limit dialog
    // -----------------------------------------------------------------
    LimitTitleDownload    => En: "Set download limit"                   , ZhCn: "设置下载上限";
    LimitTitleUpload      => En: "Set upload limit"                     , ZhCn: "设置上传上限";
    LimitProcess         => En: "Process: {name}"                           , ZhCn: "进程：{name}";
    LimitHint            => En: "Leave empty for unlimited."                , ZhCn: "留空表示不限速。";
    LimitPlaceholder     => En: "e.g. 2"                                    , ZhCn: "例如 2";
    LimitBadNumber       => En: "Enter a plain number, e.g. 2 or 0.5"       , ZhCn: "请输入一个数字，例如 2 或 0.5";

    // -----------------------------------------------------------------
    // When-transfer-finishes dialog and its banner
    // -----------------------------------------------------------------
    FinishTitle          => En: "When transfer finishes"                    , ZhCn: "传输完成后";
    FinishStart          => En: "Start"                                     , ZhCn: "开始";
    FinishUpdate         => En: "Update"                                 , ZhCn: "更新";
    FinishProcess        => En: "Process: {name}"                           , ZhCn: "进程：{name}";
    FinishExperimental   => En: "Experimental"                              , ZhCn: "实验性";
    FinishExperimentalHint => En: "New and lightly tested. A long connection outage can look like a finished transfer.", ZhCn: "新功能，测试有限。长时间断网看起来和传输完成一样。";
    FinishAction         => En: "Action"                                    , ZhCn: "电源动作";
    FinishWatch          => En: "Watch"                                     , ZhCn: "监视方向";
    FinishWatchUploadHint => En: "Upload never goes quiet for a client that keeps seeding, so the action would never run.", ZhCn: "对持续做种的客户端，上传永远不会安静下来，这个动作将一直不触发。";
    FinishThreshold      => En: "Finished when it stays below"              , ZhCn: "低于此速率视为完成";
    FinishFor            => En: "for"                                       , ZhCn: "持续";
    FinishMinute         => En: "minute"                                    , ZhCn: "分钟";
    FinishMinutes        => En: "minutes"                                   , ZhCn: "分钟";
    FinishForce          => En: "Force apps to close"                       , ZhCn: "强制关闭应用";
    FinishForceHint      => En: "Without this, an app with unsaved work can hold the shutdown up. With it, that work is lost.", ZhCn: "不勾选时，有未保存内容的应用可能让关机卡住；勾选后这些内容会丢失。";
    FinishHowItWorks     => En: "Watching starts once the process has stayed above that rate for {secs} seconds. The bar at the top shows the time left and a Cancel button, and Throttle comes back on screen near the end.", ZhCn: "进程持续高于该速率 {secs} 秒后才开始监视。顶部横幅显示剩余时间和「取消」按钮，临近结束时 Throttle 会回到前台。";
    FinishReplaces       => En: "Replaces the watch on {name}."             , ZhCn: "将替换对 {name} 的监视。";
    FinishThresholdError => En: "Enter a rate above zero, e.g. 100"         , ZhCn: "请输入大于 0 的速率，例如 100";
    FinishFailed         => En: "Power action failed: {error}"              , ZhCn: "电源动作失败：{error}";
    FinishBannerDownload  => En: "{action} when {name} finishes downloading: {status}" , ZhCn: "{name} 下载完成时{action}：{status}";
    FinishBannerUpload    => En: "{action} when {name} finishes uploading: {status}"    , ZhCn: "{name} 上传完成时{action}：{status}";
    FinishBannerBoth      => En: "{action} when {name} finishes transferring: {status}" , ZhCn: "{name} 传输完成时{action}：{status}";
    FinishBannerDetail   => En: "(below {rate} for {minutes} min)"          , ZhCn: "（低于 {rate} 持续 {minutes} 分钟）";

    // -----------------------------------------------------------------
    // Appearance (Customise window)
    // -----------------------------------------------------------------
    CsTitle              => En: "Customise"                                 , ZhCn: "自定义";
    CsCorners            => En: "Corners"                                   , ZhCn: "圆角";
    CsCornersHint        => En: "How rounded buttons, menus and windows are.", ZhCn: "按钮、菜单和窗口的圆角程度。";
    CsCornerNone         => En: "Square"                                    , ZhCn: "直角";
    CsCornerSubtle       => En: "Subtle"                                    , ZhCn: "轻微";
    CsCornerRound        => En: "Round"                                     , ZhCn: "圆角";
    CsCornerPill         => En: "Pill"                                      , ZhCn: "全圆";
    CsDensity            => En: "Density"                                   , ZhCn: "密度";
    CsDensityHint        => En: "Spacing between widgets and the height of table rows.", ZhCn: "控件间距与表格行高。";
    CsDensityCompact     => En: "Compact"                                   , ZhCn: "紧凑";
    CsDensityNormal      => En: "Normal"                                    , ZhCn: "标准";
    CsDensitySpacious    => En: "Spacious"                                  , ZhCn: "宽松";
    CsScale              => En: "Scale"                                     , ZhCn: "缩放";
    CsScaleHint          => En: "Size of everything in the window."         , ZhCn: "窗口内所有元素的大小。";
    CsScaleHint2         => En: "Ctrl + and Ctrl - also zoom; the setting is remembered.", ZhCn: "也可用 Ctrl + / Ctrl - 缩放，设置会被记住。";
    CsFont               => En: "Font"                                      , ZhCn: "字体";
    CsFontHint           => En: "The typeface used for the whole window."   , ZhCn: "整个窗口使用的字体。";
    CsFontDefault        => En: "Default"                                   , ZhCn: "默认";
    CsFontMonospace      => En: "Monospace"                                 , ZhCn: "等宽";
    CsLanguage           => En: "Language"                                  , ZhCn: "语言";
    CsLanguageHint       => En: "The language of the interface. Takes effect at once.", ZhCn: "界面语言，选择后立即生效。";
    CsLanguageSystem     => En: "(follows Windows)"                         , ZhCn: "（跟随系统）";
    CsDetails            => En: "Details"                                   , ZhCn: "细节";
    CsShadows            => En: "Shadows"                                   , ZhCn: "阴影";
    CsShadowsHint        => En: "Drop shadows under menus, popups and windows.", ZhCn: "菜单、弹出层和窗口的投影。";
    CsStripes            => En: "Table stripes"                             , ZhCn: "表格斑马纹";
    CsStripesHint        => En: "Shade every other row of the process table.", ZhCn: "进程表隔行变色。";
    CsButtonFrames       => En: "Button frames"                             , ZhCn: "按钮边框";
    CsButtonFramesHint   => En: "Draw a frame around buttons; off shows flat text buttons.", ZhCn: "给按钮画边框；关闭后是扁平文字按钮。";
    CsMonoNumbers        => En: "Monospace numbers"                         , ZhCn: "等宽数字";
    CsMonoNumbersHint    => En: "Line up the rate and total columns in a fixed width font.", ZhCn: "速率和累计列使用等宽字体对齐。";
    CsAccents            => En: "Accents"                                   , ZhCn: "强调色";
    CsCustomAccents      => En: "Custom accents"                            , ZhCn: "自定义强调色";
    CsCustomAccentsHint  => En: "Pick your own download, upload and blocked colours.", ZhCn: "自选下载、上传和封禁的颜色。";
    CsAccentDownload     => En: "Download"                                  , ZhCn: "下载";
    CsAccentUpload       => En: "Upload"                                    , ZhCn: "上传";
    CsAccentBlocked      => En: "Blocked"                                   , ZhCn: "封禁";
    CsReset              => En: "Reset to defaults"                         , ZhCn: "恢复默认";
    CsResetHint          => En: "Go back to the stock look."                , ZhCn: "回到默认外观。";

    // -----------------------------------------------------------------
    // Finish watch: directions, actions, status
    // -----------------------------------------------------------------
    TrDownload           => En: "Download"                                  , ZhCn: "下载";
    TrUpload             => En: "Upload"                                    , ZhCn: "上传";
    TrBoth               => En: "Download and upload"                       , ZhCn: "下载和上传";
    ActShutdown          => En: "Shut down"                                 , ZhCn: "关机";
    ActSleep             => En: "Sleep"                                     , ZhCn: "睡眠";
    ActHibernate         => En: "Hibernate"                                 , ZhCn: "休眠";
    StatusWaitingDownload => En: "waiting for the download to start"     , ZhCn: "等待下载开始";
    StatusWaitingUpload   => En: "waiting for the upload to start"       , ZhCn: "等待上传开始";
    StatusWaitingBoth     => En: "waiting for the transfer to start"     , ZhCn: "等待传输开始";
    // The banner reads "{name} downloading finishes", so the gerund is bare
    // there; standing alone as a status it needs its own phrasing.
    StatusDownloading    => En: "downloading"                               , ZhCn: "正在下载";
    StatusUploading      => En: "uploading"                                 , ZhCn: "正在上传";
    StatusTransferring   => En: "transferring"                              , ZhCn: "正在传输";
    StatusQuietShutdown  => En: "quiet, shutting down in {time}"            , ZhCn: "已安静，{time} 后关机";
    StatusQuietSleep     => En: "quiet, going to sleep in {time}"           , ZhCn: "已安静，{time} 后睡眠";
    StatusQuietHibernate => En: "quiet, hibernating in {time}"              , ZhCn: "已安静，{time} 后休眠";

    // -----------------------------------------------------------------
    // Tray
    // -----------------------------------------------------------------
    TrayShow             => En: "Show Throttle"                             , ZhCn: "显示 Throttle";
    TrayExit             => En: "Exit"                                      , ZhCn: "退出";
    TrayMoreRules        => En: "{count} more in the window"                , ZhCn: "还有 {count} 条在主窗口";
    TrayRuleLabel        => En: "{name}: {summary}"                         , ZhCn: "{name}：{summary}";
    TrayTooltip          => En: "Throttle\nDown {down}\nUp {up}"            , ZhCn: "Throttle\n下载 {down}\n上传 {up}";

    // -----------------------------------------------------------------
    // Bundled theme names (the palette names themselves stay as they are)
    // -----------------------------------------------------------------
    ThemeSystem          => En: "Default (follow system)"                   , ZhCn: "默认（跟随系统）";
    ThemeLight           => En: "Light"                                     , ZhCn: "浅色";
    ThemeDark            => En: "Dark"                                      , ZhCn: "深色";

    // -----------------------------------------------------------------
    // Updates
    // -----------------------------------------------------------------
    UpdateAvailable      => En: "Throttle v{version} is available (you have v{current}).", ZhCn: "Throttle v{version} 已发布（当前 v{current}）。";
    UpdateDownloading    => En: "Downloading update\u{2026}"                , ZhCn: "正在下载更新\u{2026}";
    UpdateFailed         => En: "Update failed: {error}"                    , ZhCn: "更新失败：{error}";
    UpdateInstall        => En: "Update and restart"                        , ZhCn: "更新并重启";
    UpdateNotes          => En: "Release notes"                             , ZhCn: "发行说明";
    UpdateDownload       => En: "Download"                                  , ZhCn: "下载";
    UpdateSpawnError     => En: "could not start the new version: {error}"  , ZhCn: "无法启动新版本：{error}";
    UpdateAutostartError => En: "Could not update the startup task: {error}", ZhCn: "无法更新开机启动任务：{error}";

    // -----------------------------------------------------------------
    // About
    // -----------------------------------------------------------------
    AboutTitle           => En: "About Throttle"                            , ZhCn: "关于 Throttle";
    AboutVersion         => En: "Version {version}"                         , ZhCn: "版本 {version}";
    AboutDriver          => En: "Packet driver"                             , ZhCn: "抓包驱动";
    AboutDriverVersion   => En: "WinDivert {version}"                       , ZhCn: "WinDivert {version}";
    AboutToolkit         => En: "UI toolkit"                                , ZhCn: "界面框架";
    AboutLicense         => En: "License"                                   , ZhCn: "许可证";
    AboutDataFolder      => En: "Data folder"                               , ZhCn: "数据文件夹";
    AboutCopyright       => En: "Copyright \u{a9} 2026 Francesco Gruosso"   , ZhCn: "版权所有 \u{a9} 2026 Francesco Gruosso";

    // -----------------------------------------------------------------
    // Import failure and the backend error window
    // -----------------------------------------------------------------
    ImportFailedTitle    => En: "Import failed"                             , ZhCn: "导入失败";
    ImportFailedBody     => En: "The colour theme could not be imported."   , ZhCn: "无法导入该配色主题。";
    ErrorTitle           => En: "Throttle could not start"                  , ZhCn: "Throttle 无法启动";
    ErrorBody            => En: "Throttle could not open WinDivert, the network driver it uses to measure and limit traffic. The details below say why.", ZhCn: "Throttle 无法打开 WinDivert——用于统计和限速的抓包驱动。下方详细说明原因。";
    ErrorDetails         => En: "Details:"                                  , ZhCn: "详细情况：";
    ErrorCopy            => En: "Copy details"                              , ZhCn: "复制详情";

    // -----------------------------------------------------------------
    // Driver failure report (backend::diagnose)
    // -----------------------------------------------------------------
    DiagBlockedDriver    => En: "Windows blocked {driver} from loading. Security software or a driver policy on this computer does not allow it, or this is a virtual machine that cannot load drivers. Check your antivirus history for WinDivert. On a work or managed computer, ask your IT team to allow the driver.", ZhCn: "Windows 阻止了 {driver} 加载。可能是本机的安全软件或驱动策略不允许，也可能是无法加载驱动的虚拟机。请查看杀毒软件的历史记录里有没有 WinDivert。如果在公司或受管理的电脑上，请让 IT 部门放行该驱动。";
    DiagOpenFailed       => En: "Could not open the WinDivert driver: {error}.", ZhCn: "无法打开 WinDivert 驱动：{error}。";
    DiagAccessDeniedElevated => En: "Windows denied access to the WinDivert driver even though Throttle is running as Administrator. On a work or managed computer this usually means security software or a driver policy is blocking {driver}. Check your antivirus history for a blocked or quarantined file, and ask your IT team to allow the driver.", ZhCn: "尽管 Throttle 已以管理员身份运行，Windows 仍拒绝访问 WinDivert 驱动。在公司或受管理的电脑上，这通常意味着安全软件或驱动策略拦截了 {driver}。请查看杀毒软件历史里是否有被拦截或隔离的文件，并让 IT 部门放行该驱动。";
    DiagNotElevated      => En: "Throttle is not running as Administrator. Right click throttle.exe and choose \"Run as administrator\".", ZhCn: "Throttle 没有以管理员身份运行。右键点击 throttle.exe，选择「以管理员身份运行」。";
    DiagStaleRegistration => En: "Windows already has a WinDivert driver registered, and it points at a file that no longer exists: {path}. An earlier start of Throttle from another folder (for example straight from inside the zip), or another program that uses WinDivert, left it behind. Open a Command Prompt as administrator, run \"sc delete WinDivert\", then start Throttle again.", ZhCn: "Windows 里已注册过一个 WinDivert 驱动，但它指向的文件已不存在：{path}。这可能是之前在别的文件夹里启动过 Throttle（比如直接在压缩包里运行），也可能是别的使用 WinDivert 的程序留下的。请以管理员身份打开命令提示符，执行 \"sc delete WinDivert\"，然后重新启动 Throttle。";
    DiagDriverPresent    => En: "{driver} is next to throttle.exe, but Windows could not start the driver. The usual cause is security software blocking the driver or removing its registration. Bitdefender is known to do this, and its folder exceptions do not prevent it. Check your antivirus history for WinDivert. Also make sure the Throttle folder is on a local disk (not a network drive or a cloud synced folder), then restart Windows and try again.", ZhCn: "{driver} 就在 throttle.exe 旁边，但 Windows 无法启动该驱动。常见原因是安全软件拦截了驱动或删除了它的注册项，已知 Bitdefender 会这样做，而且把文件夹加入例外也无法避免。请查看杀毒软件历史里有没有 WinDivert。另外请确认 Throttle 所在文件夹在本地磁盘上（不是网络驱动器或云同步文件夹），然后重启 Windows 再试。";
    DiagDriverMissing    => En: "{driver} was not found next to throttle.exe. Extract the whole zip into one folder. If the file disappears again, your antivirus is removing it.", ZhCn: "在 throttle.exe 旁边找不到 {driver}。请把整个压缩包完整解压到一个文件夹。如果文件再次消失，那是杀毒软件把它删掉了。";
    DiagBadSignature     => En: "Windows rejected the digital signature of {driver}. Download Throttle again in case the file is damaged. A driver signing policy on this computer can also cause this.", ZhCn: "Windows 拒绝了 {driver} 的数字签名。文件可能已损坏，请重新下载 Throttle。本机的驱动签名策略也可能导致这个问题。";
    DiagVersionConflict  => En: "Another program has already loaded a different version of the WinDivert driver. Close that program or restart Windows, then try again.", ZhCn: "另一个程序已经加载了不同版本的 WinDivert 驱动。请关闭该程序或重启 Windows 后再试。";
    DiagBfeDisabled      => En: "The Windows service \"Base Filtering Engine\" is disabled. Throttle needs it: enable and start it in services.msc, then try again.", ZhCn: "Windows 服务「基础筛选引擎」（Base Filtering Engine）已被禁用，而 Throttle 需要它。请在 services.msc 中启用并启动该服务，然后重试。";
    DiagFieldError       => En: "WinDivert error: {error}"                  , ZhCn: "WinDivert 错误：{error}";
    DiagFieldElevated    => En: "Running as Administrator: {value}"         , ZhCn: "以管理员身份运行：{value}";
    DiagFieldDriverFile  => En: "{file}: {value}"                           , ZhCn: "{file}：{value}";
    DiagFieldFolder      => En: "Folder: {value}"                           , ZhCn: "所在文件夹：{value}";
    DiagFieldRegistered  => En: "Registered driver: {value}"                , ZhCn: "已注册的驱动：{value}";
    DiagYes              => En: "yes"                                       , ZhCn: "是";
    DiagNo               => En: "no"                                        , ZhCn: "否";
    DiagUnknown          => En: "unknown"                                   , ZhCn: "未知";
    DiagFound            => En: "found"                                     , ZhCn: "存在";
    DiagMissing          => En: "missing"                                   , ZhCn: "缺失";
    DiagNone             => En: "none"                                      , ZhCn: "无";
}
