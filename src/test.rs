// Utter fixture — pure-logic goldens (config parse, JSON text extract, escape).
// The machine-line shape: `zig build test` runs these; runtime legs (subprocesses)
// are smoke territory per the cross-repo machine-line honesty law.
const std = @import "std";
const app = @import "main.rs";

pub fn test_cases() bool {
    // config parse golden: [section] key = "value"
    const cfg = app.parse_config("[stt]\nroute = \"external\"\nmodel = \"whisper-large-v3-turbo\"\n# comment\n[tts]\nvoice = \"af_heart\"\n");
    defer cfg.free();
    if (!std.mem.eql(u8, cfg.get("stt.route") orelse "", "external")) return false;
    if (!std.mem.eql(u8, cfg.get("stt.model") orelse "", "whisper-large-v3-turbo")) return false;
    if (!std.mem.eql(u8, cfg.get("tts.voice") orelse "", "af_heart")) return false;
    if (!std.mem.eql(u8, cfg.get("stt.base_url") orelse "", "")) return false; // absent key stays absent

    // json_text golden: nested field with escaped newline decoded
    const got = app.json_text("{\"result\":{\"text\":\"hi\\nthere\"}}", "text") orelse return false;
    if (!std.mem.eql(u8, got, "hi\nthere")) return false;

    // json_escape golden: quotes and backslashes doubled-escaped
    const esc = app.json_escape("a\"b\\c");
    if (!std.mem.eql(u8, esc, "a\"b\\c")) return false;

    return true;
}

pub test "Utter machine line: pure-logic goldens" = test_cases();
