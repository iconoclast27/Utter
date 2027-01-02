//! Golden tests — pure-logic assertions against landed world facts.
//!
//! These are the machine line's pure-logic attestation (runtime / DE-surface
//! truths are smoke's, per the observability gate). No network, no subprocess
//! execution: only the pure builders and parsers.

use utter::config::{Config, Section};
use utter::legs::{self, Clipboard, Plan, YDOTOOL_SOCKET};
use utter::mode::Mode;
use utter::seam::{self, Client, Claim, desktop_dir, key_int, parse_ints, probe_taken, scan_claims, shortcuts_file};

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

#[test]
fn golden_seam_mode_parse() {
    assert_eq!(Mode::parse(&["--install-hotkeys"]).unwrap(), Mode::InstallHotkeys);
    assert_eq!(Mode::parse(&["--uninstall-hotkeys"]).unwrap(), Mode::UninstallHotkeys);
}

#[test]
fn golden_seam_registration_names() {
    assert_eq!(Client::PushToTalk.storage_id(), "net.local.utter-push-to-talk.desktop");
    assert_eq!(Client::ReadSelected.storage_id(), "net.local.utter-read-selected.desktop");
    assert_eq!(Client::ReadSelected.component_unique(), "net_local_utter-read-selected_desktop");
    assert_eq!(Client::PushToTalk.mode_arg(), "--push-to-talk");
    assert_eq!(Client::PushToTalk.keyseq(), "F9");
    assert_eq!(Client::ReadSelected.keyseq(), "Ctrl+Shift+R");
    assert_eq!(Client::PushToTalk.display_name(), "Utter Push-to-talk");
}

#[test]
fn golden_seam_key_ints() {
    // Receipts measured 2027-01-01 (research doc "Key-int conventions").
    assert_eq!(key_int("F9").unwrap(), 16777224);
    assert_eq!(key_int("Ctrl+Shift+R").unwrap(), 850);
    assert_eq!(key_int("Ctrl+F9").unwrap(), 16777224 + 0x100);
    assert_eq!(key_int("Meta+B").unwrap(), 268435522);
    // Unparseable bases never match (measured live rows: Meta+/, Meta+\).
    assert!(key_int("Meta+/").is_err());
    assert!(key_int("Meta+.").is_err());
    assert!(key_int("").is_err());
}

#[test]
fn golden_seam_bind_plan() {
    let expected = Plan::new("kwriteconfig6")
        .arg("--file")
        .arg("kglobalshortcutsrc")
        .arg("--group")
        .arg("services")
        .arg("--group")
        .arg("net.local.utter-push-to-talk.desktop")
        .arg("--key")
        .arg("_launch")
        .arg("F9");
    assert_eq!(Client::PushToTalk.bind_plan(), expected);
}

#[test]
fn golden_seam_apply_plan() {
    let plan = Client::PushToTalk.apply_plan().unwrap();
    assert_eq!(plan.binary, "gdbus");
    assert_eq!(
        plan.args,
        vec![
            "call".to_string(),
            "--session".to_string(),
            "--dest".to_string(),
            "org.kde.kglobalaccel".to_string(),
            "--object-path".to_string(),
            "/kglobalaccel".to_string(),
            "--method".to_string(),
            "org.kde.KGlobalAccel.setForeignShortcutKeys".to_string(),
            "['net_local_utter-push-to-talk_desktop', '_launch', '', '']".to_string(),
            "[[16777224, 0, 0, 0],]".to_string(),
        ]
    );
    // Four ints per key, always (KDE bug 524700 — research doc).
    assert!(plan.args[plan.args.len() - 1].contains("0, 0, 0"));
}

#[test]
fn golden_seam_readback_clear_plans() {
    let rb = Client::ReadSelected.readback_plan();
    assert_eq!(rb.binary, "gdbus");
    assert_eq!(
        rb.args[rb.args.len() - 1],
        "['net_local_utter-read-selected_desktop', '_launch', '', '']".to_string(),
    );
    let cl = Client::ReadSelected.clear_plan();
    assert_eq!(cl.args[cl.args.len() - 1], "[]".to_string());
}

#[test]
fn golden_seam_probe_plan() {
    let plan = Client::PushToTalk.probe_plan().unwrap();
    assert_eq!(plan.binary, "gdbus");
    assert_eq!(plan.args[plan.args.len() - 2], "16777224".to_string());
    assert_eq!(plan.args[plan.args.len() - 1], "net_local_utter-push-to-talk_desktop".to_string());
}

#[test]
fn golden_seam_desktop_text() {
    let text = Client::PushToTalk.desktop_text("/home/danf/.local/bin/utter").unwrap();
    assert!(text.starts_with("[Desktop Entry]\n"));
    assert!(text.contains("Exec=/home/danf/.local/bin/utter --push-to-talk\n"));
    assert!(text.contains("X-KDE-GlobalAccel-CommandShortcut=true\n"));
    // The installer must never ship an unexpanded or non-absolute Exec
    // (measured: desktop-file-validate rejects '~' in Exec).
    assert!(Client::PushToTalk.desktop_text("~/.local/bin/utter").is_err());
    assert!(Client::PushToTalk.desktop_text("./bin/utter").is_err());
}

#[test]
fn golden_seam_scan_claims() {
    // Row syntax measured 2027-01-01 at ~/.config/kglobalshortcutsrc.
    let text = "[global]\nfoo=bar\n\n[services][obsidian.desktop]\n_launch=Meta+O\n\n[services][org.kde.plasma.emojier.desktop]\n_launch=Meta+.\\tMeta+;\\tMeta+Ctrl+Alt+Shift+Space\n";
    let claims = scan_claims(text);
    assert_eq!(claims.len(), 4);
    assert_eq!(claims[0].group, "[services][obsidian.desktop]");
    assert_eq!(claims[0].name, "_launch");
    assert_eq!(claims[0].keyseq, "Meta+O");
    // Tab-separated KEYSEQs are claimed in row order (measured row 2027-01-01).
    assert_eq!(claims[1].keyseq, "Meta+.");
    assert_eq!(claims[2].keyseq, "Meta+;");
    assert_eq!(claims[3].keyseq, "Meta+Ctrl+Alt+Shift+Space");
}

#[test]
fn golden_seam_conflicts() {
    // A foreign claim under another group matches by key-int, so modifier
    // order does not matter and near-misses never match.
    let text = "[services][other.desktop]\n_launch=Shift+Ctrl+R\n";
    let hits = Client::ReadSelected.conflicts_for(&text);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].group, "[services][other.desktop]");
    // Our own storage id is re-registration (idempotency), not a conflict;
    // unparseable claims (measured Meta+/ rows) never match.
    let own = "[services][net.local.utter-push-to-talk.desktop]\n_launch=F9\n";
    let unparseable = "[services][dictate.desktop]\n_launch=Meta+/	Launch\n";
    assert!(Client::PushToTalk.conflicts_for(own).is_empty());
    assert!(Client::PushToTalk.conflicts_for(unparseable).is_empty());
}

#[test]
fn golden_seam_parse_ints() {
    // gdbus reply shape measured on the live daemon 2027-01-01.
    assert_eq!(
        parse_ints("(@a(ai) [16777224, 0, 0, 0],)"),
        vec![16777224, 0, 0, 0],
    );
    assert_eq!(parse_ints("(@a(ai) [],)"), vec![]);
}

#[test]
fn golden_seam_probe_taken() {
    // isGlobalShortcutAvailable replies (free => not taken).
    assert_eq!(probe_taken("(true,)"), Some(false));
    assert_eq!(probe_taken("(false,)"), Some(true));
    assert_eq!(probe_taken("()"), None);
}
