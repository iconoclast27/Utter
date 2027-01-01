//! Golden tests — pure-logic assertions against landed world facts.
//!
//! These are the machine line's pure-logic attestation (runtime / DE-surface
//! truths are smoke's, per the observability gate). No network, no subprocess
//! execution: only the pure builders and parsers.

use utter::config::{Config, Section};
use utter::legs::{self, Clipboard, Plan, YDOTOOL_SOCKET};
use utter::mode::Mode;

#[test]
fn golden_mode_parse() {
    assert_eq!(Mode::parse(&["--push-to-talk"]).unwrap(), Mode::PushToTalk);
    assert_eq!(Mode::parse(&["push-to-talk"]).unwrap(), Mode::PushToTalk);
    assert_eq!(Mode::parse(&["--read-selected"]).unwrap(), Mode::ReadSelected);
    assert_eq!(Mode::parse(&["--state"]).unwrap(), Mode::State);
    assert_eq!(Mode::parse(&["--status"]).unwrap(), Mode::Status);
    assert_eq!(Mode::parse(&["--help"]).unwrap(), Mode::Help);
    assert_eq!(Mode::parse(&[]).unwrap(), Mode::Help);
    assert!(Mode::parse(&["--bogus"]).is_err());
}

#[test]
fn golden_config_defaults() {
    let cfg = Config::default();
    assert_eq!(
        cfg.stt,
        Section {
            route: "floor".into(),
            base_url: "".into(),
            voice: "af_heart".into(),
            speed: 1.0,
        }
    );
    assert_eq!(cfg.tts.route, "floor");
    assert_eq!(cfg.tts.speed, 1.0);
}

#[test]
fn golden_config_parse() {
    let toml = r#"
[stt]
route    = "external"
base_url = "http://127.0.0.1:8000/v1"

[tts]
route    = "external"
base_url = "http://127.0.0.1:8880/v1"
voice    = "af_heart"
speed    = 1.0
"#;
    let cfg = Config::parse(toml).unwrap();
    assert_eq!(cfg.stt.route, "external");
    assert_eq!(cfg.stt.base_url, "http://127.0.0.1:8000/v1");
    assert_eq!(cfg.tts.route, "external");
    assert_eq!(cfg.tts.base_url, "http://127.0.0.1:8880/v1");
    assert_eq!(cfg.tts.voice, "af_heart");
    assert_eq!(cfg.tts.speed, 1.0);
}

#[test]
fn golden_config_rejects_unknown_key() {
    let toml = "[stt]\nroute = \"floor\"\nbogus = \"x\"\n";
    assert!(Config::parse(toml).is_err());
}

#[test]
fn golden_config_key_before_section_errors() {
    let toml = "route = \"floor\"\n";
    assert!(Config::parse(toml).is_err());
}

#[test]
fn golden_clipboard_reader_plans() {
    assert_eq!(
        Clipboard::Xsel.reader_plan(),
        Plan::new("xsel").arg("--clipboard").arg("--output")
    );
    assert_eq!(
        Clipboard::WlPaste.reader_plan(),
        Plan::new("wl-paste").arg("--no-newline")
    );
    assert_eq!(
        Clipboard::Xclip.reader_plan(),
        Plan::new("xclip").arg("-sel").arg("clip").arg("--output")
    );
}

#[test]
fn golden_ydotool_plan() {
    let plan = legs::ydotool_plan("hello world");
    assert_eq!(plan.binary, "ydotool");
    assert_eq!(
        plan.args,
        vec!["type".to_string(), "hello world".to_string()]
    );
    assert_eq!(plan.env, vec![("YDOTOOL_SOCKET".to_string(), YDOTOOL_SOCKET.to_string())]);
    assert_eq!(YDOTOOL_SOCKET, "/run/user/1000/.ydotool_socket");
}

#[test]
fn golden_external_stt_plan() {
    let plan = legs::external_stt_plan("http://127.0.0.1:8000/v1", "/tmp/a.wav");
    assert_eq!(plan.binary, "curl");
    assert_eq!(
        plan.args,
        vec![
            "-s".to_string(),
            "-X".to_string(),
            "POST".to_string(),
            "http://127.0.0.1:8000/v1/audio/transcriptions".to_string(),
            "-F".to_string(),
            "file=@/tmp/a.wav".to_string(),
        ]
    );
}

#[test]
fn golden_external_tts_plan() {
    let plan = legs::external_tts_plan("http://127.0.0.1:8880/v1", "hi", "af_heart");
    assert_eq!(plan.binary, "curl");
    assert_eq!(
        plan.args,
        vec![
            "-s".to_string(),
            "-X".to_string(),
            "POST".to_string(),
            "http://127.0.0.1:8880/v1/audio/speech".to_string(),
            "-F".to_string(),
            "text=hi".to_string(),
            "-F".to_string(),
            "voice=af_heart".to_string(),
        ]
    );
}
