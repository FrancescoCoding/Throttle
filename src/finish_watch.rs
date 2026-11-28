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
//!    above it goes back to `Active`; staying quiet for the configured
//!    time starts the countdown.
//! 4. `Countdown`: the last chance to cancel. Traffic picking up again also
//!    cancels it. When it runs out the watch reports [`Event::Fire`].
//!
//! The watch is never persisted: it is a one shot for this run of the app.

use std::os::windows::process::CommandExt;
use std::time::{Duration, Instant};

/// Samples in a row at or above the threshold before the watch is armed.
pub const ARM_SAMPLES: u32 = 10;

/// How long the cancel window stays up before the action runs.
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
        match self {
            Transfer::Download => "Download",
            Transfer::Upload => "Upload",
            Transfer::Both => "Download and upload",
        }
    }

    /// "the download", as in "waiting for the download to start".
    pub fn noun(self) -> &'static str {
        match self {
            Transfer::Download => "download",
            Transfer::Upload => "upload",
            Transfer::Both => "transfer",
        }
    }

    /// "downloading", as in "finishes downloading".
    pub fn gerund(self) -> &'static str {
        match self {
            Transfer::Download => "downloading",
            Transfer::Upload => "uploading",
            Transfer::Both => "transferring",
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
        match self {
            PowerAction::Shutdown => "Shut down",
            PowerAction::Sleep => "Sleep",
            PowerAction::Hibernate => "Hibernate",
        }
    }

    /// Progressive form for the countdown: "Shutting down".
    pub fn progressive(self) -> &'static str {
        match self {
            PowerAction::Shutdown => "Shutting down",
            PowerAction::Sleep => "Going to sleep",
            PowerAction::Hibernate => "Hibernating",
        }
    }
}

/// The user's choices from the dialog.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub transfer: Transfer,
    /// Rates below this, in bytes per second, count as quiet.
    pub threshold: u64,
    /// How long the rate must stay quiet before the countdown starts.
    pub quiet: Duration,
    pub action: PowerAction,
    /// Shutdown only: close apps that would otherwise hold the shutdown up.
    pub force: bool,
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
    Countdown {
        until: Instant,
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
                } else if now.duration_since(since) >= self.config.quiet {
                    self.phase = Phase::Countdown {
                        until: now + COUNTDOWN,
                    };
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
            Phase::Countdown { until } if now >= until => Event::Fire,
            _ => Event::None,
        }
    }

    /// Seconds left on the countdown, or `None` outside it.
    pub fn countdown_left(&self, now: Instant) -> Option<u64> {
        match self.phase {
            Phase::Countdown { until } => {
                Some(until.saturating_duration_since(now).as_secs_f64().ceil() as u64)
            }
            _ => None,
        }
    }

    /// One line on where the watch is, for the banner.
    pub fn status(&self, now: Instant) -> String {
        match self.phase {
            Phase::Waiting { .. } => {
                format!("waiting for the {} to start", self.config.transfer.noun())
            }
            Phase::Active => self.config.transfer.gerund().to_string(),
            Phase::Quiet { since } => format!(
                "quiet, countdown starts in {}",
                clock(self.config.quiet.saturating_sub(now.duration_since(since)))
            ),
            Phase::Countdown { .. } => format!(
                "{} in {} s",
                self.config.action.progressive().to_lowercase(),
                self.countdown_left(now).unwrap_or(0)
            ),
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
    fn quiet_for_the_whole_window_starts_the_countdown_then_fires() {
        let mut now = Instant::now();
        let mut w = armed(&mut now);
        // The first quiet sample starts the clock; the window is not over yet.
        let events = feed(&mut w, &mut now, 0, QUIET.as_secs() as u32);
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
        feed(&mut w, &mut now, 0, QUIET.as_secs() as u32 - 5);
        feed(&mut w, &mut now, BUSY, 1);
        assert_eq!(w.phase, Phase::Active);
        // The quiet clock starts from scratch after the dip.
        let events = feed(&mut w, &mut now, 0, QUIET.as_secs() as u32);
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
        assert_eq!(w.status(now), "waiting for the upload to start");
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        assert_eq!(w.status(now), "uploading");
    }

    #[test]
    fn status_reads_well_in_every_phase() {
        let mut now = Instant::now();
        let mut w = watch();
        assert_eq!(w.status(now), "waiting for the download to start");
        feed(&mut w, &mut now, BUSY, ARM_SAMPLES);
        assert_eq!(w.status(now), "downloading");
        feed(&mut w, &mut now, 0, 66);
        assert_eq!(w.status(now), "quiet, countdown starts in 3:55");
        feed(&mut w, &mut now, 0, QUIET.as_secs() as u32 - 65);
        assert_eq!(w.status(now), "shutting down in 60 s");
        assert_eq!(
            w.status(now + Duration::from_millis(1500)),
            "shutting down in 59 s"
        );
    }
}
