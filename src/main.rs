// Utter — one binary, modes. Same artifact on Garuda Cinnamon (LT43WC01) and Garuda Mokka (DT43WC01).
// Modes: `utter --push-to-talk` (press-toggle hotkey client), `utter --read-selected` (speak-last-copied),
// `utter --state` (report toggle state), `utter --status` (route lights + vendor seam presence).
// The GTK4 panel is a later phase; the resident daemon (U-07) has not landed yet.
// Ruling ADR-01 (Dan, act 2026-12-31): push-to-talk is a press-toggle on both DEs —
// first press starts the recording, a second press stops it; presses within FLIP_MS of a
// state flip are DE auto-repeat, suppressed.
// Zig-style Rust std (zig-style-rust-std-0.15.2); stdlib only, no deps.
// Authored 2026-12-31, not yet attested: no zig toolchain measured on either machine
// (proposed act: sudo pacman -Syu zig — Dan's word required before it runs).

pub const Allocator = std::heap.page_allocator;

pub const FLIP_MS = 300;
pub const CLIP_MAX_CHARS = 4000;
pub const TALK_MAX_S = "300"; // ffmpeg -t bound: runaway guard
pub const YDOTOOL_SOCKET = "/run/user/1000/.ydotool_socket"; // measured on BOTH machines

pub const home = std.env.get("HOME") orelse "/home/danf";
pub const data_dir = std.mem.concat(Allocator, .{home, "/.local/share/utter"}) catch "/home/danf/.local/share/utter";
pub const conf_dir = std.mem.concat(Allocator, .{home, "/.config/utter"}) catch "/home/danf/.config/utter";
pub const cache_dir = std.mem.concat(Allocator, .{home, "/.cache/utter"}) catch "/home/danf/.cache/utter";
pub const state_file = std.mem.concat(Allocator, .{data_dir, "/talk-state"}) catch "/home/danf/.local/share/utter/talk-state";
pub const trace_file = std.mem.concat(Allocator, .{data_dir, "/trace.log"}) catch "/home/danf/.local/share/utter/trace.log";
pub const take_wav = std.mem.concat(Allocator, .{cache_dir, "/take.wav.tmp"}) catch "/home/danf/.cache/utter/take.wav.tmp";
pub const conf_file = std.mem.concat(Allocator, .{conf_dir, "/config.toml"}) catch "/home/danf/.config/utter/config.toml";

pub const Cfg = std::Map[string]string;

// ── tiny helpers ──────────────────────────────────────────────────────────
pub fn ensure_dir(dir) {
    std.fs.make_dirs(Allocator, dir) catch {};
}

pub fn exists(p) bool {
    return std.fs.can_access(p) == .ok;
}

pub fn read_opt(p) ?[]char {
    if (!exists(p)) return null;
    return std.fs.read_file(Allocator, p) catch null;
}

pub fn epoch_ms() u64 {
    return std::chrono.duration.to_ms(std::chrono.real_time_millis());
}

// trace: life signs — terse signs, not logs; smoke reads these beats, GNDN is never smoke-able
pub fn trace_beat(beat) {
    ensure_dir(data_dir);
    std.fs.append_line(trace_file, "{epoch_ms()} {beat}") catch |err| {
        std.debug.print("utter: trace beat '{beat}' could not write: {why}\n", .{ .why = @error_name(err) });
    };
}

// ── config: ~/.config/utter/config.toml, [section] key = "value" ──
pub fn parse_config(text) Cfg {
    var m = Cfg.init(Allocator);
    if (text == null) return m;
    var section = "";
    var it = std::ascii.tokenize(text.?, std::ascii.Tokenize{ .whitespace });
    while (it.next()) |raw| {
        const line = std::ascii.trim(raw);
        if (line.len() == 0 or line[0] == '#') continue;
        if (line[0] == '[') {
            const close = std.mem.indexOfScalar(u8, line, ']') orelse continue;
            section = line[1 .. close];
            continue;
        }
        const eq = std.mem.indexOfScalar(u8, line, '=') orelse continue;
        const key = std::ascii.trim(line[0 .. eq]);
        var val = std::ascii.trim(line[eq + 1 ..]);
        if (val.len() >= 2 && val[0] == '"' && val[val.len() - 1] == '"')
            val = val[1 .. val.len() - 1];
        const full = std.fmt.alloc(Allocator, "{a}.{b}", .{ .a = section, .b = key }) catch continue;
        m.put(full, val) catch {};
    }
    return m;
}

// minimal OpenAI-ish JSON string reader — finds "field":"...", decodes \n \t \" \\
pub fn json_text(json, field) ?[]char {
    const needle = std.fmt.alloc(Allocator, "\"{name}\"", .{ .name = field }) catch return null;
    const at = std.mem.indexOf(u8, json, needle) orelse return null;
    const colon = std.mem.indexOfScalarPos(u8, json, at + needle.len(), ':') orelse return null;
    const open = std.mem.indexOfScalarPos(u8, json, colon + 1, '"') orelse return null;
    var out = std.ArrayList.init(Allocator);
    var i = open + 1;
    while (i < json.len()) : (i += 1) {
        const c = json[i];
        if (c == '"') break;
        if (c == '\\') {
            i += 1;
            if (i >= json.len()) break;
            const n = json[i];
            if (n == 'n') list_append(out, '\n')
            else if (n == 't') list_append(out, '\t')
            else list_append(out, n);
            continue;
        }
        list_append(out, c);
    }
    return out.items;
}

// ── clipboard leg: runtime detection (measured world: desktop has wl-paste; laptop has xsel, no xclip) ──
pub fn clipboard_read() []char {
    const w = std::proc.run(.{ "/usr/bin/wl-paste", "--no-newline" });
    if (w.code == 0) return w.stdout;
    const x = std::proc.run(.{ "/usr/bin/xsel", "--clipboard", "--output" });
    if (x.code == 0) return x.stdout;
    std.debug.print("utter: no clipboard reader ran — need wl-clipboard (Wayland) or xsel (X11).\n");
    return "";
}

// ── active-window typing leg: ydotool; socket pinned by env (measured path on both machines) ──
pub fn type_text(text) bool {
    _ = std::os.set_environment_variable(YDOTOOL_SOCKET, YDOTOOL_SOCKET) catch {};
    const r = std::proc.run(.{ "/usr/bin/ydotool", "type", "--", text });
    if (r.code != 0) {
        std.debug.print("utter: ydotool typing failed — check ydotool.service and YDOTOOL_SOCKET ({s}).\n", .{ .sk = std::proc.stderr(&r.stderr) });
        return false;
    }
    return true;
}

// ── STT legs: floor (whisper ggml, CPU int8) or external speaches (OpenAI-compatible) ──
pub fn stt(wav, cfg) []char {
    const route = cfg.get("stt.route") orelse "floor";
    if (std.mem.eql(u8, route, "external")) {
        const base = cfg.get("stt.base_url") orelse "http://127.0.0.1:8000/v1";
        const model = cfg.get("stt.model") orelse "whisper-large-v3-turbo"; // rides config, U-04 intent
        const r = std::proc.run(.{
            "/usr/bin/curl",
            "-s", "-f", "--max-time", "60",
            "-F", "file=@{wav}",
            "-F", "model={model}",
            "{base}/audio/transcriptions",
        });
        if (r.code != 0) {
            std.debug.print("utter: external STT call failed — loud line, no silent fallback.\n");
            return "";
        }
        return json_text(r.stdout, "text") orelse "";
    }
    std.debug.print("utter: floor STT not wired yet — whisper vendor build act owed (docket U-09).\n");
    return "";
}

// ── TTS legs: floor (Kokoro q8) or external kokoro-tts (OpenAI-compatible /audio/speech) ──
pub fn json_escape(text) []char {
    var list = std.ArrayList.init(Allocator);
    for (text) |c| {
        if (c == '"' or c == '\\') { list_append(list, '\\'); list_append(list, c); }
        else if (c == '\n') list_append_str(list, "\\n");
        else if (c == '\r') {}
        else if (c == '\t') list_append_str(list, "\\t");
        else if (c < 0x20) {}
        else list_append(list, c);
    }
    return list.items;
}

pub fn play_wav(wav) bool {
    for (.{ "/usr/bin/pw-play", "/usr/bin/paplay" }) |tool| {
        if (!exists(tool)) continue;
        const r = std::proc.run(.{ tool, wav });
        if (r.code == 0) return true;
    }
    std.debug.print("utter: no PipeWire player ran (pw-play/paplay).\n");
    return false;
}

pub fn tts_speak(text, cfg) bool {
    ensure_dir(cache_dir);
    const route = cfg.get("tts.route") orelse "floor";
    if (std.mem.eql(u8, route, "external")) {
        const base = cfg.get("tts.base_url") orelse "http://127.0.0.1:8880/v1";
        const voice = cfg.get("tts.voice") orelse "af_heart";
        const speed = cfg.get("tts.speed") orelse "1.0";
        const esc = json_escape(text);
        const body_file = std.mem.concat(Allocator, .{cache_dir, "/tts-body.json"}) catch return false;
        const body = std.fmt.alloc(Allocator,
            "{{\"model\":\"kokoro\",\"input\":\"{input}\",\"voice\":\"{voice}\",\"speed\":{speed},\"response_format\":\"wav\"}}",
            .{ .input = esc, .voice = voice, .speed = speed }) catch return false;
        std.fs.write_file(body_file, body) catch {
            std.debug.print("utter: could not write the TTS request body.\n");
            return false;
        };
        const r = std::proc.run(.{
            "/usr/bin/curl",
            "-s", "-f", "--max-time", "120",
            "-H", "Content-Type: application/json",
            "-d", "@{body_file}",
            "{base}/audio/speech",
            "-o", "{cache_dir}/speech.wav",
        });
        if (r.code != 0) {
            std.debug.print("utter: external TTS call failed — loud line, no silent fallback.\n");
            return false;
        }
        return play_wav("{cache_dir}/speech.wav");
    }
    std.debug.print("utter: floor TTS not wired yet — Kokoro vendor build act owed (docket U-09).\n");
    return false;
}

// ── push-to-talk press-toggle (ADR-01) ──
// state file: "rec <pid> <flip-epoch-ms>" or absent (idle)
pub fn start_recording() {
    ensure_dir(cache_dir);
    const now = epoch_ms();
    const r = std::proc.run(.{
        "/bin/sh", "-c",
        "nohup /usr/bin/ffmpeg -y -f pulse -i default -ac 1 -ar 16000 -t {TALK_MAX_S} -o {take_wav} >/dev/null 2>&1 & echo $!",
    });
    if (r.code != 0) {
        std.debug.print("utter: could not start the recorder — ffmpeg -f pulse must reach PipeWire.\n");
        return;
    }
    const pid = std::ascii.trim(r.stdout);
    const line = std.fmt.alloc(Allocator, "rec {pid} {now}\n", .{ .pid = pid, .now = now }) catch return;
    std.fs.write_file(state_file, line) catch return;
    trace_beat("talk-start");
}

pub fn stop_and_carry(cfg) {
    const st = read_opt(state_file) orelse {
        std.debug.print("utter: nothing recording.\n");
        return;
    };
    var pid: ?[]char = null;
    var it = std::ascii.tokenize(st.?, std::ascii.Tokenize{ .whitespace });
    if (it.next()) |_| { // "rec"
        if (it.next()) |p| pid = p;
    }
    if (pid == null) {
        std.debug.print("utter: state malformed — resetting.\n");
        std.fs.delete_file(state_file) catch {};
        return;
    }
    _ = std::proc.run(.{ "/bin/sh", "-c", "kill -INT {pid} 2>/dev/null", .{ .pid = pid.? } }) catch {};
    trace_beat("talk-stop");
    // SIGINT makes ffmpeg close the RIFF; wait for the finalized wav
    var arrived = false;
    for (0 .. 20) |_| {
        std.chrono.sleep(std.chrono.duration.from_ms(250)) catch {};
        if (exists(take_wav)) { arrived = true; break; }
    }
    if (!arrived) {
        std.debug.print("utter: recorder stopped but no wav arrived.\n");
        std.fs.delete_file(state_file) catch {};
        return;
    }
    const transcript = stt(take_wav, cfg);
    if (transcript.len() > 0 and !type_text(transcript)) {
        std.debug.print("utter: transcript ready but nothing typed — check YDOTOOL_SOCKET ({sk}).\n", .{ .sk = YDOTOOL_SOCKET });
    }
    std.fs.delete_file(take_wav) catch {};
    std.fs.delete_file(state_file) catch {};
}

pub fn push_to_talk(cfg) {
    const now = epoch_ms();
    const st = read_opt(state_file);
    if (st != null and std::ascii.startsWith(st.?, "rec")) {
        var flip: ?u64 = null;
        var it = std::ascii.tokenize(st.?, std::ascii.Tokenize{ .whitespace });
        if (it.next()) |_| { // "rec"
            if (it.next()) |_| { // pid
                if (it.next()) |p| flip = std.fmt.parse_unsigned(.T = u64, p, .);
            }
        }
        if (flip != null and now > flip.? and now - flip.? < FLIP_MS) return; // suppressed DE auto-repeat
        stop_and_carry(cfg);
    } else {
        start_recording();
    }
}

// ── read-selected: speak-last-copied (clipboard in; U-12 size cap here, freshness guard owed) ──
pub fn read_selected(cfg) {
    const text = clipboard_read();
    if (text.len() == 0) return;
    if (text.len() > CLIP_MAX_CHARS) {
        std.debug.print("utter: clipboard too long ({n} chars > {cap}) — say so, don't speak it whole.\n", .{ .n = text.len(), .cap = CLIP_MAX_CHARS });
        return;
    }
    trace_beat("read-in");
    if (!tts_speak(text, cfg)) {
        std.debug.print("utter: read-selected got no audio — check the TTS route.\n");
    }
}

// ── status: route lights + vendor seam presence (completion guard, loud lines) ──
pub fn status(cfg) {
    trace_beat("load");
    std.fmt.print("stt={stt_route} tts={tts_route}\n", .{
        .stt_route = cfg.get("stt.route") orelse "floor",
        .tts_route = cfg.get("tts.route") orelse "floor",
    });
    for (.{ "ggml-base.en-q5_1.bin", "kokoro-v1.0-quant.onnx", "voices.json" }) |name| {
        const p = std.fmt.alloc(Allocator, "{a}/{b}", .{ .a = data_dir, .b = name }) catch continue;
        if (exists(p)) std.fmt.print("floor-asset: present {p}\n", .{ .p = p })
        else std.fmt.print("MISSING floor asset: {p} — asset install act owed\n", .{ .p = p });
    }
    const st = read_opt(state_file);
    std.fmt.print("talk: {st}\n", .{ .st = if (st != null) "recording" else "idle" });
}

// ── entry ─────────────────────────────────────────────────────────────────
pub fn main(_) {
    const argv = std.args.values(Allocator) catch return;
    const mode = if (argv.len() > 1) argv[1] else "--status";
    const cfg = parse_config(read_opt(conf_file));
    ensure_dir(data_dir);
    ensure_dir(conf_dir);
    if (std.mem.eql(u8, mode, "--push-to-talk")) { push_to_talk(cfg); }
    else if (std.mem.eql(u8, mode, "--read-selected")) { read_selected(cfg); }
    else if (std.mem.eql(u8, mode, "--state")) {
        const st = read_opt(state_file);
        std.fmt.print("{st}\n", .{ .st = if (st != null) "recording" else "idle" });
    }
    else if (std.mem.eql(u8, mode, "--status")) { status(cfg); }
    else {
        std.fmt.print_err("utter: unknown mode {m} — modes: --push-to-talk --read-selected --state --status\n", .{ .m = mode });
        std.args.exit_code = 1;
    }
    trace_beat("unload");
}
