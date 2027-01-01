//! Subprocess leg builders.
//!
//! Pure `Plan` builders (testable, `PartialEq`-comparable) that materialize
//! into real `std::process::Command` at call time via `Plan::command`. Nothing
//! here executes; the mode handlers do. This keeps the machine line pure-logic
//! while the legs are real, not GNDN.

use std::process::Command;

/// A describable command plan — pure, comparable for golden tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub binary: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

impl Plan {
    pub fn new(binary: impl Into<String>) -> Plan {
        Plan {
            binary: binary.into(),
            args: Vec::new(),
            env: Vec::new(),
        }
    }

    pub fn arg(mut self, a: impl Into<String>) -> Plan {
        self.args.push(a.into());
        self
    }

    pub fn args(mut self, it: impl IntoIterator<Item = impl Into<String>>) -> Plan {
        for x in it {
            self.args.push(x.into());
        }
        self
    }

    pub fn env(mut self, k: impl Into<String>, v: impl Into<String>) -> Plan {
        self.env.push((k.into(), v.into()));
        self
    }

    /// Materialize into a real std Command.
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(&self.binary);
        cmd.args(&self.args);
        for (k, v) in &self.env {
            cmd.env(k, v);
        }
        cmd
    }
}

/// Clipboard reader kinds (world facts: Wayland → `wl-paste`; X11 laptop →
/// `xsel`, which is present while `xclip` is absent — U-01's receipt).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clipboard {
    WlPaste,
    Xsel,
    Xclip,
}

impl Clipboard {
    pub fn reader_plan(&self) -> Plan {
        match self {
            Clipboard::WlPaste => Plan::new("wl-paste").arg("--no-newline"),
            Clipboard::Xsel => Plan::new("xsel").arg("--clipboard").arg("--output"),
            Clipboard::Xclip => Plan::new("xclip")
                .arg("-sel")
                .arg("clip")
                .arg("--output"),
        }
    }
}

/// ydotool socket measured on both machines (U-08 receipt).
pub const YDOTOOL_SOCKET: &str = "/run/user/1000/.ydotool_socket";

/// Detect the clipboard reader for the current session.
pub fn detect_clipboard() -> Clipboard {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        Clipboard::WlPaste
    } else {
        // X11 (laptop carries xsel; xclip absent per U-01).
        Clipboard::Xsel
    }
}

/// ydotool type plan for a literal string (U-08: set the socket explicitly).
pub fn ydotool_plan(text: &str) -> Plan {
    Plan::new("ydotool")
        .arg("type")
        .arg(text)
        .env("YDOTOOL_SOCKET", YDOTOOL_SOCKET)
}

/// External STT: POST a WAV to speaches `/audio/transcriptions` (leg 4).
pub fn external_stt_plan(base_url: &str, wav_path: &str) -> Plan {
    let url = format!("{}/audio/transcriptions", base_url.trim_end_matches('/'));
    Plan::new("curl")
        .arg("-s")
        .arg("-X")
        .arg("POST")
        .arg(&url)
        .arg("-F")
        .arg(format!("file=@{}", wav_path))
}

/// External TTS: POST text+voice to kokoro-tts `/audio/speech` (leg 5).
pub fn external_tts_plan(base_url: &str, text: &str, voice: &str) -> Plan {
    let url = format!("{}/audio/speech", base_url.trim_end_matches('/'));
    Plan::new("curl")
        .arg("-s")
        .arg("-X")
        .arg("POST")
        .arg(&url)
        .arg("-F")
        .arg(format!("text={}", text))
        .arg("-F")
        .arg(format!("voice={}", voice))
}
