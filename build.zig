// Utter build — Zig-style Rust std (zig-style-rust-std-0.15.2). No dependencies; stdlib only.
// Machine line: `zig build build` then `zig build test` (U-13 is Zig-shaped, not cargo).
// NOTE: build.zig is authored but UNATTESTED — no zig toolchain measured on either machine.
const std = @import "std";

pub fn build(g: build, a: alloc) void {
    const exe = g.add_exe("utter", .{ .deps = .{}, .roots = .{ .dir = "src", .filter = "" } });
    _ = g.bind_arena(exe, a);

    const t = g.add_exe("utter-test", .{ .deps = .{}, .roots = .{ .dir = "src", .filter = "test" } });
    _ = g.bind_arena(t, a);
    g.add_run("test", .{ .exe = t, .args = .{} });
}
