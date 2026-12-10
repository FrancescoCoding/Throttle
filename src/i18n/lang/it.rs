//! Italian (Italiano).
//!
//! Buttons and menus follow the Windows Italian terms; hints and the driver
//! report use the infinitive. Download and upload stay as they are, the way
//! Italian users already say them.

crate::i18n::translations! {
    // -----------------------------------------------------------------
    // Common, reused across windows
    // -----------------------------------------------------------------
    CommonClose => "Chiudi";
    CommonCancel => "Annulla";
    CommonEdit => "Modifica";
    CommonDismiss => "Ignora";
    CommonApply => "Applica";

    // -----------------------------------------------------------------
    // Menu bar: File
    // -----------------------------------------------------------------
    MenuFile => "File";
    MenuFileImportTheme => "Importa tema\u{2026}";
    MenuFileRules => "Apri file delle regole";
    MenuFileLog => "Apri file di log";
    MenuFileData => "Apri cartella dati";
    MenuFileExit => "Esci";

    // Menu bar: Settings
    MenuSettings => "Impostazioni";
    SetMinimizeToTray => "Riduci nell'area di notifica";
    SetMinimizeToTrayHint => "Ridurre a icona nasconde Throttle nell'area di notifica invece che nella barra delle applicazioni.";
    SetCloseToTray => "Chiudi nell'area di notifica";
    SetCloseToTrayHint => "Il pulsante X nasconde Throttle nell'area di notifica. File > Esci lo chiude comunque.";
    SetStartMinimized => "Avvia ridotto a icona";
    SetStartMinimizedHint => "Si apre nell'area di notifica anziché in una finestra.";
    SetAutostart => "Avvia con Windows";
    SetAutostartHint => "Avvia Throttle nell'area di notifica all'accesso a Windows.";
    SetTrayUnavailable => "L'area di notifica non è disponibile.";

    // Menu bar: Themes
    MenuThemes => "Temi";
    ThemesEditor => "Editor";
    ThemesDark => "Scuri";
    ThemesLight => "Chiari";
    ThemesImported => "Importati";
    ThemesRemove => "Rimuovi";
    ThemesSurprise => "Sorprendimi";
    ThemesCustomise => "Personalizza\u{2026}";

    // Menu bar: View
    MenuView => "Visualizza";
    ViewColumns => "Colonne";
    ViewPlot => "Grafico";
    ViewAlwaysOnTop => "Sempre in primo piano";
    ViewCompact => "Compatta (nascondi grafico in alto)";
    ViewFilterBox => "Casella di filtro";
    PlotFill => "Area riempita";
    PlotLineWidth => "Spessore linea";
    PlotHistory => "Intervallo del grafico in alto";
    PlotHistory1Min => "1 minuto";
    PlotHistory2Min => "2 minuti";
    PlotHistory5Min => "5 minuti";
    PlotHistory10Min => "10 minuti";
    PlotResetView => "Reimposta vista";

    // Menu bar: Help
    MenuHelp => "Guida";
    MenuHelpDocs => "Documentazione";
    MenuHelpIssue => "Segnala un problema";
    MenuHelpUpdate => "Aggiornamento disponibile: v{version}\u{2026}";
    MenuHelpCheckUpdate => "Cerca aggiornamenti\u{2026}";
    MenuHelpLicense => "Visualizza licenza";
    MenuHelpNotices => "Note di terze parti";
    MenuHelpCoffee => "Offrimi un caffè";
    MenuHelpReleases => "Release";
    MenuHelpAbout => "Informazioni su Throttle";

    // -----------------------------------------------------------------
    // Process table and detail panel
    // -----------------------------------------------------------------
    ColProcess => "Processo";
    RowUnknown => "Sconosciuto";
    RowSystem => "Sistema";
    ColFlows => "Flussi";
    ColDown => "Download";
    ColUp => "Upload";
    ColTotalDown => "Download totale";
    ColTotalUp => "Upload totale";
    ColRule => "Regola";
    FilterPlaceholder => "Filtra processi (Ctrl+F)";
    FilterClear => "Cancella";
    FilterActive => "Attivi";
    FilterActiveHint => "Solo i processi con traffico in corso";
    FilterCount => "{shown} di {total}";
    DetailEmpty => "Selezionare un processo per vederne i dettagli";
    DetailPid => "PID";
    DetailFlows => "Flussi";
    DetailDownload => "Download";
    DetailUpload => "Upload";
    DetailTotalDown => "Download totale";
    DetailTotalUp => "Upload totale";
    DetailRule => "Regola";
    DetailHistory => "Storico (al secondo)";
    DetailPlotResetHint => "Doppio clic sul grafico per reimpostare la vista";
    DetailPlotUsageHint => "Scorrere per lo zoom sull'asse del tempo, trascinare per spostarsi, doppio clic per reimpostare, clic destro per le opzioni";
    OpenFolder => "Apri {folder}";

    // Rate and total columns
    TotalDown => "Download {rate}";
    TotalUp => "Upload {rate}";
    ProcessCountOne => "{count} processo";
    ProcessCountOther => "{count} processi";
    RateDownShort => "DL {rate}";
    RateUpShort => "UL {rate}";
    RuleBlocked => "BLOCCATO";
    RuleOff => "Disattivata: {summary}";

    // -----------------------------------------------------------------
    // Right-click menu on a process
    // -----------------------------------------------------------------
    CtxUnattributed => "Il traffico non attribuito non può essere limitato";
    CtxSystemWarning => "Traffico del kernel: include tunnel VPN, condivisioni di rete e Windows Update";
    CtxSetDownLimit => "Imposta limite di download\u{2026}";
    CtxSetUpLimit => "Imposta limite di upload\u{2026}";
    CtxBlock => "Blocca";
    CtxUnblock => "Sblocca";
    CtxWhenFinished => "Al termine del trasferimento\u{2026}";
    CtxEditPower => "Modifica azione di alimentazione\u{2026}";
    CtxCancelPower => "Annulla azione di alimentazione";
    CtxDisableRule => "Disattiva regola";
    CtxEnableRule => "Attiva regola";
    CtxRemoveRule => "Rimuovi regola";

    // -----------------------------------------------------------------
    // Set limit dialog
    // -----------------------------------------------------------------
    LimitTitleDownload => "Imposta limite di download";
    LimitTitleUpload => "Imposta limite di upload";
    LimitProcess => "Processo: {name}";
    LimitHint => "Lasciare vuoto per nessun limite.";
    LimitPlaceholder => "es. 2";
    LimitBadNumber => "Inserire solo un numero, es. 2 o 0.5";

    // -----------------------------------------------------------------
    // When-transfer-finishes dialog and its banner
    // -----------------------------------------------------------------
    FinishTitle => "Al termine del trasferimento";
    FinishStart => "Avvia";
    FinishUpdate => "Aggiorna";
    FinishProcess => "Processo: {name}";
    FinishExperimental => "Sperimentale";
    FinishExperimentalHint => "Funzione nuova e poco testata. Una lunga interruzione della connessione può sembrare un trasferimento terminato.";
    FinishAction => "Azione";
    FinishWatch => "Monitora";
    FinishWatchUploadHint => "Con un client che continua il seeding l'upload non si ferma mai, quindi l'azione non verrebbe mai eseguita.";
    FinishThreshold => "Terminato quando resta sotto";
    FinishFor => "per";
    FinishMinute => "minuto";
    FinishMinutes => "minuti";
    FinishForce => "Forza la chiusura delle app";
    FinishForceHint => "Senza questa opzione, un'app con modifiche non salvate può bloccare l'arresto. Con l'opzione attiva, quelle modifiche vanno perse.";
    FinishHowItWorks => "Il monitoraggio inizia quando il processo è rimasto sopra quella velocità per {secs} secondi. La barra in alto mostra il tempo rimanente e un pulsante Annulla, e Throttle torna in primo piano verso la fine.";
    FinishReplaces => "Sostituisce il monitoraggio su {name}.";
    FinishThresholdError => "Inserire una velocità maggiore di zero, es. 100";
    FinishFailed => "Azione di alimentazione non riuscita: {error}";
    FinishBannerDownload => "{action} al termine del download di {name}: {status}";
    FinishBannerUpload => "{action} al termine dell'upload di {name}: {status}";
    FinishBannerBoth => "{action} al termine del trasferimento di {name}: {status}";
    FinishBannerDetail => "(sotto {rate} per {minutes} min)";

    // -----------------------------------------------------------------
    // Appearance (Customise window)
    // -----------------------------------------------------------------
    CsTitle => "Personalizza";
    CsCorners => "Angoli";
    CsCornersHint => "Quanto sono arrotondati pulsanti, menu e finestre.";
    CsCornerNone => "Squadrati";
    CsCornerSubtle => "Lievi";
    CsCornerRound => "Arrotondati";
    CsCornerPill => "A pillola";
    CsDensity => "Densità";
    CsDensityHint => "Spaziatura tra i controlli e altezza delle righe della tabella.";
    CsDensityCompact => "Compatta";
    CsDensityNormal => "Normale";
    CsDensitySpacious => "Ampia";
    CsScale => "Scala";
    CsScaleHint => "Dimensione di tutti gli elementi della finestra.";
    CsScaleHint2 => "Anche Ctrl + e Ctrl - regolano lo zoom; l'impostazione viene ricordata.";
    CsFont => "Carattere";
    CsFontHint => "Il tipo di carattere usato in tutta la finestra.";
    CsFontDefault => "Predefinito";
    CsFontMonospace => "Monospaziato";
    CsLanguage => "Lingua";
    CsLanguageHint => "La lingua dell'interfaccia. Ha effetto subito.";
    CsLanguageSystem => "Segui Windows";
    CsDetails => "Dettagli";
    CsShadows => "Ombre";
    CsShadowsHint => "Ombre sotto menu, popup e finestre.";
    CsStripes => "Righe alternate";
    CsStripesHint => "Ombreggia una riga sì e una no nella tabella dei processi.";
    CsButtonFrames => "Bordi dei pulsanti";
    CsButtonFramesHint => "Disegna un bordo attorno ai pulsanti; se disattivato, i pulsanti sono solo testo.";
    CsMonoNumbers => "Numeri monospaziati";
    CsMonoNumbersHint => "Allinea le colonne di velocità e totali con un carattere a larghezza fissa.";
    CsAccents => "Colori di risalto";
    CsCustomAccents => "Colori personalizzati";
    CsCustomAccentsHint => "Scegliere i colori per download, upload e blocco.";
    CsAccentDownload => "Download";
    CsAccentUpload => "Upload";
    CsAccentBlocked => "Bloccato";
    CsReset => "Ripristina predefiniti";
    CsResetHint => "Torna all'aspetto originale.";

    // -----------------------------------------------------------------
    // Finish watch: directions, actions, status
    // -----------------------------------------------------------------
    TrDownload => "Download";
    TrUpload => "Upload";
    TrBoth => "Download e upload";
    ActShutdown => "Arresta il sistema";
    ActSleep => "Sospendi";
    ActHibernate => "Iberna";
    StatusWaitingDownload => "in attesa che inizi il download";
    StatusWaitingUpload => "in attesa che inizi l'upload";
    StatusWaitingBoth => "in attesa che inizi il trasferimento";
    StatusDownloading => "download in corso";
    StatusUploading => "upload in corso";
    StatusTransferring => "trasferimento in corso";
    StatusQuietShutdown => "inattivo, arresto tra {time}";
    StatusQuietSleep => "inattivo, sospensione tra {time}";
    StatusQuietHibernate => "inattivo, ibernazione tra {time}";

    // -----------------------------------------------------------------
    // Tray
    // -----------------------------------------------------------------
    TrayShow => "Mostra Throttle";
    TrayExit => "Esci";
    TrayMoreRulesOne => "{count} altra nella finestra";
    TrayMoreRulesOther => "Altre {count} nella finestra";
    TrayRuleLabel => "{name}: {summary}";
    TrayTooltip => "Throttle\nDownload {down}\nUpload {up}";

    // -----------------------------------------------------------------
    // Bundled theme names (the palette names themselves stay as they are)
    // -----------------------------------------------------------------
    ThemeSystem => "Predefinito (segui il sistema)";
    ThemeLight => "Chiaro";
    ThemeDark => "Scuro";

    // -----------------------------------------------------------------
    // Updates
    // -----------------------------------------------------------------
    UpdateAvailable => "Throttle v{version} è disponibile (versione attuale v{current}).";
    UpdateDownloading => "Download dell'aggiornamento\u{2026}";
    UpdateFailed => "Aggiornamento non riuscito: {error}";
    UpdateInstall => "Aggiorna e riavvia";
    UpdateNotes => "Note sulla versione";
    UpdateDownload => "Scarica";
    UpdateSpawnError => "impossibile avviare la nuova versione: {error}";
    UpdateAutostartError => "Impossibile aggiornare l'attività di avvio: {error}";

    // -----------------------------------------------------------------
    // About
    // -----------------------------------------------------------------
    AboutTitle => "Informazioni su Throttle";
    AboutVersion => "Versione {version}";
    AboutDriver => "Driver di rete";
    AboutDriverVersion => "WinDivert {version}";
    AboutToolkit => "Toolkit UI";
    AboutLicense => "Licenza";
    AboutDataFolder => "Cartella dati";
    AboutCopyright => "Copyright \u{a9} 2026 Francesco Gruosso";

    // -----------------------------------------------------------------
    // Import failure and the backend error window
    // -----------------------------------------------------------------
    ImportFailedTitle => "Importazione non riuscita";
    ImportFailedBody => "Impossibile importare il tema di colori.";
    ErrorTitle => "Impossibile avviare Throttle";
    ErrorBody => "Throttle non è riuscito ad aprire WinDivert, il driver di rete che usa per misurare e limitare il traffico. I dettagli qui sotto spiegano il motivo.";
    ErrorDetails => "Dettagli:";
    ErrorCopy => "Copia dettagli";

    // -----------------------------------------------------------------
    // Driver failure report (backend::diagnose)
    // -----------------------------------------------------------------
    DiagBlockedDriver => "Windows ha impedito il caricamento di {driver}. Un software di sicurezza o un criterio sui driver di questo computer non lo consente, oppure si tratta di una macchina virtuale che non può caricare driver. Cercare WinDivert nella cronologia dell'antivirus. Su un computer aziendale o gestito, chiedere al reparto IT di consentire il driver.";
    DiagOpenFailed => "Impossibile aprire il driver WinDivert: {error}.";
    DiagAccessDeniedElevated => "Windows ha negato l'accesso al driver WinDivert anche se Throttle è in esecuzione come amministratore. Su un computer aziendale o gestito, di solito significa che un software di sicurezza o un criterio sui driver sta bloccando {driver}. Controllare nella cronologia dell'antivirus se c'è un file bloccato o messo in quarantena e chiedere al reparto IT di consentire il driver.";
    DiagNotElevated => "Throttle non è in esecuzione come amministratore. Fare clic con il pulsante destro su throttle.exe e scegliere \"Esegui come amministratore\".";
    DiagStaleRegistration => "In Windows è già registrato un driver WinDivert che punta a un file che non esiste più: {path}. Lo ha lasciato un avvio precedente di Throttle da un'altra cartella (per esempio direttamente dall'interno dello zip) oppure un altro programma che usa WinDivert. Aprire un prompt dei comandi come amministratore, eseguire \"sc delete WinDivert\" e poi avviare di nuovo Throttle.";
    DiagDriverPresent => "{driver} si trova accanto a throttle.exe, ma Windows non è riuscito ad avviare il driver. Di solito la causa è un software di sicurezza che blocca il driver o ne rimuove la registrazione. Bitdefender è noto per farlo, e le sue eccezioni sulle cartelle non lo impediscono. Cercare WinDivert nella cronologia dell'antivirus. Verificare inoltre che la cartella di Throttle si trovi su un disco locale (non un'unità di rete o una cartella sincronizzata nel cloud), quindi riavviare Windows e riprovare.";
    DiagDriverMissing => "{driver} non è stato trovato accanto a throttle.exe. Estrarre l'intero zip in un'unica cartella. Se il file scompare di nuovo, è l'antivirus a rimuoverlo.";
    DiagBadSignature => "Windows ha rifiutato la firma digitale di {driver}. Scaricare di nuovo Throttle nel caso il file sia danneggiato. Anche un criterio di firma dei driver su questo computer può causare il problema.";
    DiagVersionConflict => "Un altro programma ha già caricato una versione diversa del driver WinDivert. Chiudere quel programma o riavviare Windows, quindi riprovare.";
    DiagBfeDisabled => "Il servizio di Windows \"Motore filtro base\" (Base Filtering Engine) è disabilitato. Throttle ne ha bisogno: abilitarlo e avviarlo in services.msc, quindi riprovare.";
    DiagFieldError => "Errore WinDivert: {error}";
    DiagFieldElevated => "In esecuzione come amministratore: {value}";
    DiagFieldDriverFile => "{file}: {value}";
    DiagFieldFolder => "Cartella: {value}";
    DiagFieldRegistered => "Driver registrato: {value}";
    DiagYes => "sì";
    DiagNo => "no";
    DiagUnknown => "sconosciuto";
    DiagFound => "trovato";
    DiagMissing => "mancante";
    DiagNone => "nessuno";
}
