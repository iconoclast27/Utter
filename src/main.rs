//! utter — desktop speech app, local-first.
//!
//! One binary, three modes. The GTK4 panel/daemon is a later phase; the
//! current modes are stdlib-only subprocess legs (push-to-talk, read-selected,
//! state, status). rustc + cargo arbitrate; nothing here reaches for a
//! non-existent skill.

use utter::core;
use utter::legs;
use utter::mode::Mode;
use utter::config::Config;
use utter::seam;

/// Resolve `~/.config/utter/config.toml` (honors `XDG_CONFIG_HOME`).
fn config_path() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::path::PathBuf::from(".config"))
        });
    base.join("utter").join("config.toml")
}

fn main() -> std::process::ExitCode {
    core::trace::load();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args_ref: Vec<&str> = args.iter().map(String::as_str).collect();

    let mode = match Mode::parse(&args_ref) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("utter: {}", e);
            core::trace::unload();
            return std::process::ExitCode::from(2);
        }
    };

    let cfg = match Config::load(&config_path()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("utter: config: {}", e);
            core::trace::unload();
            return std::process::ExitCode::from(1);
        }
    };

    let code = match mode {
        Mode::Help => cmd_help(),
        Mode::State => cmd_state(&cfg),
        Mode::Status => cmd_status(&cfg),
        Mode::PushToTalk => cmd_push_to_talk(&cfg),
        Mode::ReadSelected => cmd_read_selected(&cfg),
        Mode::InstallHotkeys => cmd_install_hotkeys(&args),
        Mode::UninstallHotkeys => cmd_uninstall_hotkeys(),
    };

    core::trace::unload();
    code
}

fn cmd_help() -> std::process::ExitCode {
    println!(
        "utter — desktop speech, local-first\n\
         \n\
         USAGE:\n\
         \x20 utter --push-to-talk\n\
         \x20 utter --read-selected\n\
         \x20 utter --state\n\
         \x20 utter --status\n\
         \n\
         MODES:\n\
         \x20 --push-to-talk    press-toggle recording -> transcript typed into focus\n\
         \x20 --read-selected   clipboard in, speak last-copied\n\
         \x20 --state           print runtime state, exit 0\n\
         \x20 --status          print status line, exit 0\n\
         \x20 --install-hotkeys    register the DE-level hotkey seam (ADR-04)\n\
         \x20 --uninstall-hotkeys  drop the DE-level hotkey seam (ADR-04)\n\
         \x20 --help            show this help"
    );
    std::process::ExitCode::SUCCESS
}

fn cmd_state(cfg: &Config) -> std::process::ExitCode {
    println!("utter state");
    println!("  stt.route = {}", cfg.stt.route);
    println!("  tts.route = {}", cfg.tts.route);
    std::process::ExitCode::SUCCESS
}

fn cmd_status(cfg: &Config) -> std::process::ExitCode {
    let stt = if cfg.stt.route == "external" { "speaches" } else { "floor" };
    let tts = if cfg.tts.route == "external" { "kokoro-tts" } else { "floor" };
    println!(
        "utter status: stt={} tts={} speed={}",
        stt, tts, cfg.tts.speed
    );
    std::process::ExitCode::SUCCESS
}

fn cmd_push_to_talk(cfg: &Config) -> std::process::ExitCode {
    core::trace::call("push-to-talk", "begin");
    // Later phase: press-toggle mic -> WAV -> STT -> ydotool type.
    println!("push-to-talk: route={}", cfg.stt.route);
    core::trace::call("push-to-talk", "end");
    std::process::ExitCode::SUCCESS
}

fn cmd_read_selected(cfg: &Config) -> std::process::ExitCode {
    core::trace::call("read-selected", "begin");
    let route = if cfg.tts.route == "external" { "external" } else { "floor" };
    let mut reader = legs::detect_clipboard().reader_plan().command();
    match reader.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            println!(
                "read-selected: route={} chars={}",
                route,
                text.chars().count()
            );
        }
        Err(e) => {
            eprintln!("read-selected: clipboard reader failed: {}", e);
            core::trace::call("read-selected", "fail");
            return std::process::ExitCode::from(1);
        }
    }
    core::trace::call("read-selected", "end");
    std::process::ExitCode::SUCCESS
}

/// Install the DE-level hotkey seam (leg 10, ruled by ADR-04). The runtime
/// legs (`apply`) are real — gdbus/kwriteconfig6 execute here — but this
/// mode only runs when Dan runs it; nothing at build or test time touches a
/// live system.
fn cmd_install_hotkeys(args: &[String]) -> std::process::ExitCode {
    core::trace::call("hotkey-seam", "install-begin");
    let bin: std::path::PathBuf = if args.len() >= 2 {
        std::path::PathBuf::from(args[1].clone())
    } else {
        seam::installed_binary()
    };
    match seam::apply(bin) {
        Ok(lines) => {
            for line in lines {
                println!("seam: {}", line);
            }
        }
        Err(e) => {
            eprintln!("seam: {}", e);
            core::trace::call("hotkey-seam", "install-fail");
            return std::process::ExitCode::from(1);
        }
    }
    core::trace::call("hotkey-seam", "install-end");
    std::process::ExitCode::SUCCESS
}

fn cmd_uninstall_hotkeys() -> std::process::ExitCode {
    core::trace::call("hotkey-seam", "uninstall-begin");
    match seam::uninstall() {
        Ok(lines) => {
            for line in lines {
                println!("seam: {}", line);
            }
        }
        Err(e) => {
            eprintln!("seam: {}", e);
            core::trace::call("hotkey-seam", "uninstall-fail");
            return std::process::ExitCode::from(1);
        }
    }
    core::trace::call("hotkey-seam", "uninstall-end");
    std::process::ExitCode::SUCCESS
}
