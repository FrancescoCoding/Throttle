//! Simplified Chinese.
//!
//! One line per key, in the order of `en.rs`. A key left out shows in English.

crate::i18n::translations! {
    // -----------------------------------------------------------------
    // Common, reused across windows
    // -----------------------------------------------------------------
    CommonClose => "关闭";
    CommonCancel => "取消";
    CommonEdit => "编辑";
    CommonDismiss => "忽略";
    CommonApply => "应用";

    // -----------------------------------------------------------------
    // Menu bar: File
    // -----------------------------------------------------------------
    MenuFile => "文件";
    MenuFileImportTheme => "导入主题\u{2026}";
    MenuFileRules => "打开规则文件";
    MenuFileLog => "打开日志文件";
    MenuFileData => "打开数据文件夹";
    MenuFileExit => "退出";

    // Menu bar: Settings
    MenuSettings => "设置";
    SetMinimizeToTray => "最小化到托盘";
    SetMinimizeToTrayHint => "最小化时隐藏到托盘，而不是任务栏。";
    SetCloseToTray => "关闭到托盘";
    SetCloseToTrayHint => "点 X 按钮时隐藏到托盘；文件 > 退出 才会真正关闭。";
    SetStartMinimized => "启动时最小化";
    SetStartMinimizedHint => "启动后直接进入托盘，不显示窗口。";
    SetAutostart => "开机自动启动";
    SetAutostartHint => "登录 Windows 时在托盘中启动 Throttle。";
    SetTrayUnavailable => "系统托盘不可用。";
    SetLanguage => "语言";
    SetLanguageSystem => "跟随系统";
    SetLanguageHelp => "帮助翻译 Throttle\u{2026}";

    // Menu bar: Themes
    MenuThemes => "主题";
    ThemesEditor => "编辑器";
    ThemesDark => "深色";
    ThemesLight => "浅色";
    ThemesImported => "已导入";
    ThemesRemove => "移除";
    ThemesSurprise => "随机一个";
    ThemesCustomise => "自定义\u{2026}";

    // Menu bar: View
    MenuView => "视图";
    ViewColumns => "列";
    ViewPlot => "图表";
    ViewAlwaysOnTop => "总在最前";
    ViewCompact => "紧凑模式（隐藏顶部图表）";
    ViewFilterBox => "过滤框";
    PlotFill => "填充面积";
    PlotLineWidth => "线宽";
    PlotHistory => "顶部图表时间范围";
    PlotHistory1Min => "1 分钟";
    PlotHistory2Min => "2 分钟";
    PlotHistory5Min => "5 分钟";
    PlotHistory10Min => "10 分钟";
    PlotResetView => "重置视图";

    // Menu bar: Help
    MenuHelp => "帮助";
    MenuHelpDocs => "文档";
    MenuHelpIssue => "反馈问题";
    MenuHelpUpdate => "有可用更新：v{version}\u{2026}";
    MenuHelpCheckUpdate => "检查更新\u{2026}";
    MenuHelpLicense => "查看许可证";
    MenuHelpNotices => "第三方声明";
    MenuHelpCoffee => "请我喝杯咖啡";
    MenuHelpReleases => "发行版";
    MenuHelpAbout => "关于 Throttle";

    // -----------------------------------------------------------------
    // Process table and detail panel
    // -----------------------------------------------------------------
    ColProcess => "进程";
    RowUnknown => "未知";
    RowSystem => "系统";
    ColFlows => "连接数";
    ColDown => "下载";
    ColUp => "上传";
    ColTotalDown => "累计下载";
    ColTotalUp => "累计上传";
    ColRule => "规则";
    FilterPlaceholder => "筛选进程（Ctrl+F）";
    FilterClear => "清除";
    FilterActive => "活跃";
    FilterActiveHint => "只显示当前有流量的进程";
    FilterCount => "{shown} / {total}";
    DetailEmpty => "选择一个进程查看详情";
    DetailPid => "PID";
    DetailFlows => "连接数";
    DetailDownload => "下载";
    DetailUpload => "上传";
    DetailTotalDown => "累计下载";
    DetailTotalUp => "累计上传";
    DetailRule => "规则";
    DetailHistory => "历史速率（每秒）";
    DetailPlotResetHint => "双击图表可重置视图";
    DetailPlotUsageHint => "滚轮缩放时间轴，拖动平移，双击重置，右键更多选项";
    OpenFolder => "打开 {folder}";

    // Rate and total columns
    TotalDown => "下载 {rate}";
    TotalUp => "上传 {rate}";
    ProcessCountOne => "{count} 个进程";
    ProcessCountOther => "{count} 个进程";
    RateDownShort => "下 {rate}";
    RateUpShort => "上 {rate}";
    RuleBlocked => "已封禁";
    RuleOff => "已停用：{summary}";

    // -----------------------------------------------------------------
    // Right-click menu on a process
    // -----------------------------------------------------------------
    CtxUnattributed => "无法归因的流量不能限速";
    CtxSystemWarning => "内核流量：包含 VPN 隧道、网络共享与 Windows 更新";
    CtxSetDownLimit => "设置下载限速\u{2026}";
    CtxSetUpLimit => "设置上传限速\u{2026}";
    CtxBlock => "封禁";
    CtxUnblock => "解除封禁";
    CtxWhenFinished => "传输完成后\u{2026}";
    CtxEditPower => "编辑电源动作\u{2026}";
    CtxCancelPower => "取消电源动作";
    CtxDisableRule => "停用规则";
    CtxEnableRule => "启用规则";
    CtxRemoveRule => "移除规则";

    // -----------------------------------------------------------------
    // Set limit dialog
    // -----------------------------------------------------------------
    LimitTitleDownload => "设置下载上限";
    LimitTitleUpload => "设置上传上限";
    LimitProcess => "进程：{name}";
    LimitHint => "留空表示不限速。";
    LimitPlaceholder => "例如 2";
    LimitBadNumber => "请输入一个数字，例如 2 或 0.5";

    // -----------------------------------------------------------------
    // When-transfer-finishes dialog and its banner
    // -----------------------------------------------------------------
    FinishTitle => "传输完成后";
    FinishStart => "开始";
    FinishUpdate => "更新";
    FinishProcess => "进程：{name}";
    FinishExperimental => "实验性";
    FinishExperimentalHint => "新功能，测试有限。长时间断网看起来和传输完成一样。";
    FinishAction => "电源动作";
    FinishWatch => "监视方向";
    FinishWatchUploadHint => "对持续做种的客户端，上传永远不会安静下来，这个动作将一直不触发。";
    FinishThreshold => "低于此速率视为完成";
    FinishFor => "持续";
    FinishMinute => "分钟";
    FinishMinutes => "分钟";
    FinishForce => "强制关闭应用";
    FinishForceHint => "不勾选时，有未保存内容的应用可能让关机卡住；勾选后这些内容会丢失。";
    FinishHowItWorks => "进程持续高于该速率 {secs} 秒后才开始监视。顶部横幅显示剩余时间和「取消」按钮，临近结束时 Throttle 会回到前台。";
    FinishReplaces => "将替换对 {name} 的监视。";
    FinishThresholdError => "请输入大于 0 的速率，例如 100";
    FinishFailed => "电源动作失败：{error}";
    FinishBannerDownload => "{name} 下载完成时{action}：{status}";
    FinishBannerUpload => "{name} 上传完成时{action}：{status}";
    FinishBannerBoth => "{name} 传输完成时{action}：{status}";
    FinishBannerDetail => "（低于 {rate} 持续 {minutes} 分钟）";

    // -----------------------------------------------------------------
    // Appearance (Customise window)
    // -----------------------------------------------------------------
    CsTitle => "自定义";
    CsCorners => "圆角";
    CsCornersHint => "按钮、菜单和窗口的圆角程度。";
    CsCornerNone => "直角";
    CsCornerSubtle => "轻微";
    CsCornerRound => "圆角";
    CsCornerPill => "全圆";
    CsDensity => "密度";
    CsDensityHint => "控件间距与表格行高。";
    CsDensityCompact => "紧凑";
    CsDensityNormal => "标准";
    CsDensitySpacious => "宽松";
    CsScale => "缩放";
    CsScaleHint => "窗口内所有元素的大小。";
    CsScaleHint2 => "也可用 Ctrl + / Ctrl - 缩放，设置会被记住。";
    CsFont => "字体";
    CsFontHint => "整个窗口使用的字体。";
    CsFontDefault => "默认";
    CsFontMonospace => "等宽";
    CsDetails => "细节";
    CsShadows => "阴影";
    CsShadowsHint => "菜单、弹出层和窗口的投影。";
    CsStripes => "表格斑马纹";
    CsStripesHint => "进程表隔行变色。";
    CsButtonFrames => "按钮边框";
    CsButtonFramesHint => "给按钮画边框；关闭后是扁平文字按钮。";
    CsMonoNumbers => "等宽数字";
    CsMonoNumbersHint => "速率和累计列使用等宽字体对齐。";
    CsAccents => "强调色";
    CsCustomAccents => "自定义强调色";
    CsCustomAccentsHint => "自选下载、上传和封禁的颜色。";
    CsAccentDownload => "下载";
    CsAccentUpload => "上传";
    CsAccentBlocked => "封禁";
    CsReset => "恢复默认";
    CsResetHint => "回到默认外观。";

    // -----------------------------------------------------------------
    // Finish watch: directions, actions, status
    // -----------------------------------------------------------------
    TrDownload => "下载";
    TrUpload => "上传";
    TrBoth => "下载和上传";
    ActShutdown => "关机";
    ActSleep => "睡眠";
    ActHibernate => "休眠";
    StatusWaitingDownload => "等待下载开始";
    StatusWaitingUpload => "等待上传开始";
    StatusWaitingBoth => "等待传输开始";
    StatusDownloading => "正在下载";
    StatusUploading => "正在上传";
    StatusTransferring => "正在传输";
    StatusQuietShutdown => "已安静，{time} 后关机";
    StatusQuietSleep => "已安静，{time} 后睡眠";
    StatusQuietHibernate => "已安静，{time} 后休眠";

    // -----------------------------------------------------------------
    // Tray
    // -----------------------------------------------------------------
    TrayShow => "显示 Throttle";
    TrayExit => "退出";
    TrayMoreRulesOne => "还有 {count} 条在主窗口";
    TrayMoreRulesOther => "还有 {count} 条在主窗口";
    TrayRuleLabel => "{name}：{summary}";
    TrayTooltip => "Throttle\n下载 {down}\n上传 {up}";

    // -----------------------------------------------------------------
    // Bundled theme names (the palette names themselves stay as they are)
    // -----------------------------------------------------------------
    ThemeSystem => "默认（跟随系统）";
    ThemeLight => "浅色";
    ThemeDark => "深色";

    // -----------------------------------------------------------------
    // Updates
    // -----------------------------------------------------------------
    UpdateAvailable => "Throttle v{version} 已发布（当前 v{current}）。";
    UpdateDownloading => "正在下载更新\u{2026}";
    UpdateFailed => "更新失败：{error}";
    UpdateInstall => "更新并重启";
    UpdateNotes => "发行说明";
    UpdateDownload => "下载";
    UpdateSpawnError => "无法启动新版本：{error}";
    UpdateAutostartError => "无法更新开机启动任务：{error}";

    // -----------------------------------------------------------------
    // About
    // -----------------------------------------------------------------
    AboutTitle => "关于 Throttle";
    AboutVersion => "版本 {version}";
    AboutDriver => "抓包驱动";
    AboutDriverVersion => "WinDivert {version}";
    AboutToolkit => "界面框架";
    AboutLicense => "许可证";
    AboutDataFolder => "数据文件夹";
    AboutCopyright => "版权所有 \u{a9} 2026 Francesco Gruosso";

    // -----------------------------------------------------------------
    // Import failure and the backend error window
    // -----------------------------------------------------------------
    ImportFailedTitle => "导入失败";
    ImportFailedBody => "无法导入该配色主题。";
    ErrorTitle => "Throttle 无法启动";
    ErrorBody => "Throttle 无法打开 WinDivert——用于统计和限速的抓包驱动。下方详细说明原因。";
    ErrorDetails => "详细情况：";
    ErrorCopy => "复制详情";

    // -----------------------------------------------------------------
    // Driver failure report (backend::diagnose)
    // -----------------------------------------------------------------
    DiagBlockedDriver => "Windows 阻止了 {driver} 加载。可能是本机的安全软件或驱动策略不允许，也可能是无法加载驱动的虚拟机。请查看杀毒软件的历史记录里有没有 WinDivert。如果在公司或受管理的电脑上，请让 IT 部门放行该驱动。";
    DiagOpenFailed => "无法打开 WinDivert 驱动：{error}。";
    DiagAccessDeniedElevated => "尽管 Throttle 已以管理员身份运行，Windows 仍拒绝访问 WinDivert 驱动。在公司或受管理的电脑上，这通常意味着安全软件或驱动策略拦截了 {driver}。请查看杀毒软件历史里是否有被拦截或隔离的文件，并让 IT 部门放行该驱动。";
    DiagNotElevated => "Throttle 没有以管理员身份运行。右键点击 throttle.exe，选择「以管理员身份运行」。";
    DiagStaleRegistration => "Windows 里已注册过一个 WinDivert 驱动，但它指向的文件已不存在：{path}。这可能是之前在别的文件夹里启动过 Throttle（比如直接在压缩包里运行），也可能是别的使用 WinDivert 的程序留下的。请以管理员身份打开命令提示符，执行 \"sc delete WinDivert\"，然后重新启动 Throttle。";
    DiagDriverPresent => "{driver} 就在 throttle.exe 旁边，但 Windows 无法启动该驱动。常见原因是安全软件拦截了驱动或删除了它的注册项，已知 Bitdefender 会这样做，而且把文件夹加入例外也无法避免。请查看杀毒软件历史里有没有 WinDivert。另外请确认 Throttle 所在文件夹在本地磁盘上（不是网络驱动器或云同步文件夹），然后重启 Windows 再试。";
    DiagDriverMissing => "在 throttle.exe 旁边找不到 {driver}。请把整个压缩包完整解压到一个文件夹。如果文件再次消失，那是杀毒软件把它删掉了。";
    DiagBadSignature => "Windows 拒绝了 {driver} 的数字签名。文件可能已损坏，请重新下载 Throttle。本机的驱动签名策略也可能导致这个问题。";
    DiagVersionConflict => "另一个程序已经加载了不同版本的 WinDivert 驱动。请关闭该程序或重启 Windows 后再试。";
    DiagBfeDisabled => "Windows 服务「基础筛选引擎」（Base Filtering Engine）已被禁用，而 Throttle 需要它。请在 services.msc 中启用并启动该服务，然后重试。";
    DiagFieldError => "WinDivert 错误：{error}";
    DiagFieldElevated => "以管理员身份运行：{value}";
    DiagFieldDriverFile => "{file}：{value}";
    DiagFieldFolder => "所在文件夹：{value}";
    DiagFieldRegistered => "已注册的驱动：{value}";
    DiagYes => "是";
    DiagNo => "否";
    DiagUnknown => "未知";
    DiagFound => "存在";
    DiagMissing => "缺失";
    DiagNone => "无";
}
