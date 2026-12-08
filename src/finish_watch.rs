//! "When transfer finishes": watch one process and run a power action once
//! its download, its upload or both have gone quiet.
//!
//! [`FinishWatch`] is a small state machine fed one rate per snapshot (about
//! once a second) with the time passed in, so it can be tested without
//! waiting. Which rate that is comes from [`Transfer::rate`]:
//!
//! 1. `Waiting`: nothing happens until the rate has been at or above the
//!    threshold for [`ARM_SAMPLES`] samples in a row. An idle process can
//!    therefore never trigger the action, and neither can a stray burst.
//! 2. `Active`: armed. The first sample below the threshold starts the
//!    quiet clock.
//! 3. `Quiet`: the rate has stayed below the threshold. Any sample at or
//!    above it goes back to `Active`.
//! 4. `Countdown`: the end of the quiet time (see [`Config::countdown`]),
//!    when the app window comes back so the watch can still be cancelled.
//!    Traffic picking up again also cancels it.
//!    When the configured time is up the watch reports [`Event::Fire`].
//!
//! The watch is never persisted: it is a one shot for this run of the app.

use std::os::windows::process::CommandExt;
use std::time::{Duration, Instant};

use crate::i18n::{Lang, Tr, trf};

/// Samples in a row at or above the threshold before the watch is armed.
pub const ARM_SAMPLES: u32 = 10;

/// How long before the action the app window comes back on screen.
pub const COUNTDOWN: Duration = Duration::from_secs(60);

/// Keep `shutdown.exe` from flashing a console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Which direction of a process's traffic the watch follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    Download,
    Upload,
    /// Finished only once download and upload are quiet together.
    Both,
}

impl Transfer {
    pub const ALL: [Transfer; 3] = [Transfer::Download, Transfer::Upload, Transfer::Both];

    pub fn label(self) -> &'static str {
        self.label_in(Lang::current())
    }

    /// [`Self::label`] in an explicit language.
    pub fn label_in(self, lang: Lang) -> &'static str {
        match self {
            Transfer::Download => Tr::TrDownload.text_in(lang),
            Transfer::Upload => Tr::TrUpload.text_in(lang),
            Transfer::Both => Tr::TrBoth.text_in(lang),
        }
    }

    /// The rate to feed the watch from a process's two rates. For `Both` it
    /// is the larger one, so either direction keeps the watch active.
    pub fn rate(self, down: u64, up: u64) -> u64 {
        match self {
            Transfer::Download => down,
            Transfer::Upload => up,
            Transfer::Both => down.max(up),
        }
    }
}

/// What to do once the transfer has finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Shutdown,
    Sleep,
    Hibernate,
}

impl PowerAction {
    pub const ALL: [PowerAction; 3] = [
        PowerAction::Shutdown,
        PowerAction::Sleep,
        PowerAction::Hibernate,
    ];

    /// Imperative label for the dropdown and the banner: "Shut down".
    pub fn label(self) -> &'static str {
        self.label_in(Lang::current())
    }

    /// [`Self::label`] in an explicit language.
    pub fn label_in(self, lang: Lang) -> &'static str {
        match self {
            PowerAction::Shutdown => Tr::ActShutdown.text_in(lang),
            PowerAction::Sleep => Tr::ActSleep.text_in(lang),
            PowerAction::Hibernate => Tr::ActHibernate.text_in(lang),
        }
    }
}

/// The user's choices from the dialog.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub transfer: Transfer,
    /// Rates below this, in bytes per second, count as quiet.
    pub threshold: u64,
    /// How long the rate must stay quiet before the action runs. The
    /// countdown is the end of this time, not added to it.
    pub quiet: Duration,
    pub action: PowerAction,
    /// Shutdown only: close apps that would otherwise hold the shutdown up.
    pub force: bool,
}

impl Config {
    /// Length of the countdown: [`COUNTDOWN`], or half the quiet time
    /// when that is shorter, so a short quiet time is not all countdown.
    pub fn countdown(&self) -> Duration {
        COUNTDOWN.min(self.quiet / 2)
    }
}

/// Where the watch is. See the module docs for the transitions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Not armed yet; `seen` busy samples in a row so far.
    Waiting {
        seen: u32,
    },
    Active,
    Quiet {
        since: Instant,
    },
    /// Still counted from when the rate went quiet.
    Countdown {
        since: Instant,
    },
}

/// What a sample or a tick changed, for the caller to act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    None,
    /// The countdown just started: bring the window up so it can be cancelled.
    CountdownStarted,
    /// The countdown ran out: run the action now.
    Fire,
}

/// A running watch on one process.
#[derive(Debug, Clone)]
pub struct FinishWatch {
    /// Lowercase executable path, the key of the process in a snapshot.
    pub exe_path: String,
    /// File name for display.
    pub name: String,
    pub config: Config,
    pub phase: Phase,
}

impl FinishWatch {
    pub fn new(exe_path: String, name: String, config: Config) -> Self {
        Self {
            exe_path,
            name,
            config,
            phase: Phase::Waiting { seen: 0 },
        }
    }

    /// Apply new choices from the dialog to a running watch. Progress is
    /// kept unless a different direction is now watched; a countdown is
    /// judged again on the next sample, since the quiet time may have grown.
    pub fn reconfigure(&mut self, config: Config) {
        if config.transfer != self.config.transfer {
            self.phase = Phase::Waiting { seen: 0 };
        } else if let Phase::Countdown { since } = self.phase {
            self.phase = Phase::Quiet { since };
        }
        self.config = config;
    }

    /// Feed the rate from one snapshot (see [`Transfer::rate`]). A process
    /// missing from the snapshot (it exited, as launchers often do when
    /// done) counts as zero.
    pub fn sample(&mut self, rate: u64, now: Instant) -> Event {
        let busy = rate >= self.config.threshold;
        match self.phase {
            Phase::Waiting { seen } => {
                self.phase = if !busy {
                    Phase::Waiting { seen: 0 }
                } else if seen + 1 >= ARM_SAMPLES {
                    Phase::Active
                } else {
                    Phase::Waiting { seen: seen + 1 }
                };
            }
            Phase::Active => {
                if !busy {
                    self.phase = Phase::Quiet { since: now };
                }
            }
            Phase::Quiet { since } => {
                if busy {
                    self.phase = Phase::Active;
                } else if now.duration_since(since) + self.config.countdown() >= self.config.quiet {
                    self.phase = Phase::Countdown { since };
                    return Event::CountdownStarted;
                }
            }
            Phase::Countdown { .. } => {
                if busy {
                    self.phase = Phase::Active;
                }
            }
        }
        Event::None
    }

    /// Check the countdown against the clock. Called every frame, since the
    /// deadline must not wait for the next snapshot.
    pub fn tick(&self, now: Instant) -> Event {
        match self.phase {
            Phase::Countdown { since } if now >= since + self.config.quiet => Event::Fire,
            _ => Event::None,
        }
    }

    /// Seconds left on the countdown, or `None` outside it.
    pub fn countdown_left(&self, now: Instant) -> Option<u64> {
        match self.phase {
            Phase::Countdown { since } => {
                let until = since + self.config.quiet;
                Some(until.saturating_duration_since(now).as_secs_f64().ceil() as u64)
            }
            _ => None,
        }
    }

    /// One line on where the watch is, for the banner.
    pub fn status(&self, now: Instant) -> String {
        self.status_in(now, Lang::current())
    }

    /// [`Self::status`] in an explicit language, so a test never depends on
    /// the process-wide setting.
    pub fn status_in(&self, now: Instant, lang: Lang) -> String {
        match self.phase {
            // One full sentence per direction: a language may need a
            // different article or preposition for each, which a {noun}
            // placeholder cannot express.
            Phase::Waiting { .. } => match self.config.transfer {
                Transfer::Download => Tr::StatusWaitingDownload.text_in(lang),
                Transfer::Upload => Tr::StatusWaitingUpload.text_in(lang),
                Transfer::Both => Tr::StatusWaitingBoth.text_in(lang),
            }
            .to_string(),
            Phase::Active => match self.config.transfer {
                Transfer::Download => Tr::StatusDownloading.text_in(lang),
                Transfer::Upload => Tr::StatusUploading.text_in(lang),
                Transfer::Both => Tr::StatusTransferring.text_in(lang),
            }
            .to_string(),
            // One timer for the whole quiet time: the countdown is only
            // when the window comes back, not a second clock.
            //
            // One key per action rather than "{action} in {time}": the action
            // sits in the middle of the sentence and a language may need to
            // inflect it, which a template cannot do.
            Phase::Quiet { since } | Phase::Countdown { since } => {
                let time = clock(self.config.quiet.saturating_sub(now.duration_since(since)));
                match self.config.action {
                    PowerAction::Shutdown => trf!(StatusQuietShutdown, lang: lang, time = time),
                    PowerAction::Sleep => trf!(StatusQuietSleep, lang: lang, time = time),
                    PowerAction::Hibernate => trf!(StatusQuietHibernate, lang: lang, time = time),
                }
            }
        }
    }
}

/// `m:ss` for the banner.
fn clock(d: Duration) -> String {
    let secs = d.as_secs();
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// Run the power action. Shutdown and hibernate go through `shutdown.exe`;
/// sleep has no command line of its own, so it uses the power API from a
/// thread, because that call only returns when the machine wakes up again.
pub fn run(action: PowerAction, force: bool) -> Result<(), String> {
    tracing::info!("transfer finished: running {action:?} (force: {force})");
    match action {
        PowerAction::Shutdown => {
            // `/t 0`: our own countdown has already run. A delay above zero
            // would also imply `/f`, which is the user's choice to make.
            let mut args = vec!["/s", "/t", "0"];
            if force {
                args.push("/f");
            }
            shutdown_exe(&args)
        }
        PowerAction::Hibernate => shutdown_exe(&["/h"]),
        PowerAction::Sleep => {
            std::thread::spawn(|| {
                if let Err(e) = sleep() {
                    tracing::error!("sleep failed: {e}");
                }
            });
            Ok(())
        }
    }
}

fn shutdown_exe(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("shutdown")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("could not run shutdown.exe: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if message.is_empty() {
            format!("shutdown.exe failed ({})", out.status)
        } else {
            message
        })
    }
}

/// Suspend to RAM. The call needs the shutdown privilege, which an elevated
/// token holds but leaves switched off, so it is enabled first.
fn sleep() -> Result<(), String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
    use windows::Win32::Security::{
        AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
        SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows::Win32::System::Power::SetSuspendState;
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    // SAFETY: plain Win32 calls on this process's own token; every pointer
    // is to a local that outlives its call, and the token handle is closed.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        )
        .map_err(|e| format!("could not open the process token: {e}"))?;
        let mut luid = LUID::default();
        let enabled = LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut luid).and_then(|()| {
            let privileges = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None)
        });
        let _ = CloseHandle(token);
        // Not fatal: the suspend call below reports the failure that matters.
        if let Err(e) = enabled {
            tracing::warn!("could not enable the shutdown privilege: {e}");
        }
        if SetSuspendState(false, false, false) {
            Ok(())
        } else {
            Err(format!(
                "SetSuspendState failed: {}",
                std::io::Error::last_os_error()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THRESHOLD: u64 = 100 * 1024;
    const BUSY: u64 = 5 * 1024 * 1024;
    const QUIET: Duration = Duration::from_secs(300);

    fn watch() -> FinishWatch {
        FinishWatch::new(
            r"c:\games\launcher.exe".to_string(),
            "launcher.exe".to_string(),
            Config {
                transfer: Transfer::Download,
                threshold: THRESHOLD,
                quiet: QUIET,
                action: PowerAction::Shutdown,
                force: false,
            },
        )
    }

    /// Feed `count` samples of `rate`, one second apart, starting at `*now`.
    /// Returns the events that were not `None`.
    fn feed(w: &mut FinishWatch, now: &mut Instant, rate: u64, count: u32) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..count {
            *now += Duration::from_secs(1);
            let e = w.sample(rate, *now);
            if e != Event::None {
                events.push(e);
            }
        }
        events
    }

    /// A watch that has armed and is in `Active`.
    fn armed(now: &mut Instant) -> FinishWatch {
        let mut w = watch();
        feed(&mut w, now, BUSY, ARM_SAMPLES);
        assert_eq!(w.phase, Phase::Active);
        w
    }

    #[test]
    fn an_idle_process_never_arms() {
        let mut w = watch();
        let mut now = Instant::now();
        let events = feed(&mut w, &mut now, 0, 3600);
        assert!(events.is_empty());
        assert_eq!(w.phase, Phase::Waiting { seen: 0 });
        assert_eq!(w.tick(now), Event::None);
    }

    #[test]
    fn a_short_burst_does_not_arm() {
        let mut w = watch();
        let mut now = Instant::now();
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES - 1);
        feed(&mut w, &mut now, 0, 1);
        assert_eq!(w.phase, Phase::Waiting { seen: 0 });
        // The run must be unbroken: the count starts over.
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES - 1);
        assert!(matches!(w.phase, Phase::Waiting { .. }));
    }

    #[test]
    fn the_threshold_itself_counts_as_downloading() {
        let mut w = watch();
        let mut now = Instant::now();
        feed(&mut w, &mut now, THRESHOLD, ARM_SAMPLES);
        assert_eq!(w.phase, Phase::Active);
        feed(&mut w, &mut now, THRESHOLD - 1, 1);
        assert!(matches!(w.phase, Phase::Quiet { .. }));
    }

    #[test]
    fn the_countdown_is_the_end_of_the_quiet_time_then_fires() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        // The first quiet sample starts the clock; the countdown is the last
        // minute of the five, so four minutes pass first.
        let events = feed(&mut w, &mut now, 0, (QUIET - COUNTDOWN).as_secs() as u32);
        assert!(events.is_empty());
        assert!(matches!(w.phase, Phase::Quiet { .. }));
        let events = feed(&mut w, &mut now, 0, 1);
        assert_eq!(events, vec![Event::CountdownStarted]);
        assert_eq!(w.countdown_left(now), Some(COUNTDOWN.as_secs()));

        assert_eq!(
            w.tick(now + COUNTDOWN - Duration::from_millis(1)),
            Event::None
        );
        assert_eq!(w.tick(now + COUNTDOWN), Event::Fire);
    }

    #[test]
    fn a_dip_shorter_than_the_window_is_ignored() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        let before_countdown = (QUIET - COUNTDOWN).as_secs() as u32;
        feed(&mut w, &mut now, 0, before_countdown - 5);
        feed(&mut w, &mut now, BUSY, 1);
        assert_eq!(w.phase, Phase::Active);
        // The quiet clock starts from scratch after the dip.
        let events = feed(&mut w, &mut now, 0, before_countdown);
        assert!(events.is_empty());
    }

    #[test]
    fn background_chatter_below_the_threshold_still_counts_as_quiet() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        let events = feed(&mut w, &mut now, THRESHOLD / 2, QUIET.as_secs() as u32 + 1);
        assert_eq!(events, vec![Event::CountdownStarted]);
    }

    #[test]
    fn traffic_during_the_countdown_cancels_it() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        feed(&mut w, &mut now, 0, QUIET.as_secs() as u32 + 1);
        assert!(matches!(w.phase, Phase::Countdown { .. }));
        feed(&mut w, &mut now, BUSY, 1);
        assert_eq!(w.phase, Phase::Active);
        assert_eq!(w.tick(now + COUNTDOWN), Event::None);
        assert_eq!(w.countdown_left(now), None);
    }

    #[test]
    fn a_short_quiet_time_is_half_countdown() {
        let mut w = watch();
        w.config.quiet = Duration::from_secs(60);
        assert_eq!(w.config.countdown(), Duration::from_secs(30));
        let mut now = Instant::now();
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        let events = feed(&mut w, &mut now, 0, 30);
        assert!(events.is_empty());
        let events = feed(&mut w, &mut now, 0, 1);
        assert_eq!(events, vec![Event::CountdownStarted]);
        assert_eq!(w.countdown_left(now), Some(30));
        assert_eq!(w.tick(now + Duration::from_secs(30)), Event::Fire);
    }

    #[test]
    fn reconfiguring_keeps_progress_and_rejudges_a_countdown() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        feed(&mut w, &mut now, 0, QUIET.as_secs() as u32);
        assert!(matches!(w.phase, Phase::Countdown { .. }));

        // A longer quiet time: back to quiet, with the clock kept.
        let mut longer = w.config;
        longer.quiet = QUIET * 2;
        w.reconfigure(longer);
        assert!(matches!(w.phase, Phase::Quiet { .. }));
        assert!(feed(&mut w, &mut now, 0, 1).is_empty());
        assert_eq!(w.status_in(now, Lang::En), "quiet, shutting down in 5:00");

        // Watching another direction starts over.
        let mut upload = w.config;
        upload.transfer = Transfer::Upload;
        w.reconfigure(upload);
        assert_eq!(w.phase, Phase::Waiting { seen: 0 });
    }

    #[test]
    fn the_transfer_picks_which_rate_is_watched() {
        assert_eq!(Transfer::Download.rate(5, 9), 5);
        assert_eq!(Transfer::Upload.rate(5, 9), 9);
        // Either direction keeps a watch on both active.
        assert_eq!(Transfer::Both.rate(5, 9), 9);
        assert_eq!(Transfer::Both.rate(9, 5), 9);
        assert_eq!(Transfer::Both.rate(0, 0), 0);
    }

    #[test]
    fn status_names_the_watched_direction() {
        let mut w = watch();
        w.config.transfer = Transfer::Upload;
        let mut now = Instant::now();
        assert_eq!(
            w.status_in(now, Lang::En),
            "waiting for the upload to start"
        );
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        assert_eq!(w.status_in(now, Lang::En), "uploading");
    }

    #[test]
    fn status_reads_well_in_every_phase() {
        let mut now = Instant::now();
        let mut w = watch();
        assert_eq!(
            w.status_in(now, Lang::En),
            "waiting for the download to start"
        );
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        assert_eq!(w.status_in(now, Lang::En), "downloading");
        feed(&mut w, &mut now, 0, 66);
        assert_eq!(w.status_in(now, Lang::En), "quiet, shutting down in 3:55");
        feed(
            &mut w,
            &mut now,
            0,
            (QUIET - COUNTDOWN).as_secs() as u32 - 65,
        );
        assert_eq!(w.status_in(now, Lang::En), "quiet, shutting down in 1:00");
        assert_eq!(
            w.status_in(now + Duration::from_millis(1500), Lang::En),
            "quiet, shutting down in 0:58"
        );
    }

    /// The same phases in Chinese, so a broken translation of the status line
    /// is caught here instead of on screen.
    #[test]
    fn status_reads_well_in_chinese() {
        let mut now = Instant::now();
        let mut w = watch();
        assert_eq!(w.status_in(now, Lang::ZhCn), "等待下载开始");
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        assert_eq!(w.status_in(now, Lang::ZhCn), "正在下载");
        feed(&mut w, &mut now, 0, 66);
        assert_eq!(w.status_in(now, Lang::ZhCn), "已安静，3:55 后关机");
    }
}
