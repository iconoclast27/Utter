//! Mode dispatch — the three verbs in one binary. Pure and testable.

/// The runnable modes of `utter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    PushToTalk,
    ReadSelected,
    State,
    Status,
    Help,
    InstallHotkeys,
    UninstallHotkeys,
}

impl Mode {
    /// Parse argv (excluding the program name) into a Mode.
    pub fn parse(args: &[&str]) -> Result<Mode, String> {
        match args.first().copied() {
            Some("--push-to-talk") | Some("push-to-talk") => Ok(Mode::PushToTalk),
            Some("--read-selected") | Some("read-selected") => Ok(Mode::ReadSelected),
            Some("--state") => Ok(Mode::State),
            Some("--status") => Ok(Mode::Status),
            Some("--install-hotkeys") => Ok(Mode::InstallHotkeys),
            Some("--uninstall-hotkeys") => Ok(Mode::UninstallHotkeys),
            Some("--help") | Some("-h") | None => Ok(Mode::Help),
            Some(other) => Err(format!("unknown mode {:?}", other)),
        }
    }

    /// Stable machine-readable name.
    pub fn as_str(&self) -> &'static str {
        match self {
            Mode::PushToTalk => "push-to-talk",
            Mode::ReadSelected => "read-selected",
            Mode::State => "state",
            Mode::Status => "status",
            Mode::Help => "help",
            Mode::InstallHotkeys => "install-hotkeys",
            Mode::UninstallHotkeys => "uninstall-hotkeys",
        }
    }
}
