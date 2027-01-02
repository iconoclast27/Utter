# Docket — Utter

Open-by-ruling set for Utter. Do not reopen any row without re-reading it. A ruling is Dan's act; the ruling doc (ADR or dated act) is named by the row once landed.

| Row | Shape | What awaits |
| --- | --- | --- |
| U-01 | laptop measurements | **CLOSED (measured 2026-12-31, ssh BatchMode to `danf@lt43wc01.local`):** clipboard = `xsel` present, `xclip` absent (`wl-paste` present but X11 session — inert); `ydotool 1.0.4-4` installed, `ydotool.service` active, `ydotoold` running; PipeWire default source `alsa_input.pci-0000_00_1f.3.analog-stereo`; `pw-play`/`paplay`/`espeak-ng` present. Clipboard leg's X11 tool is **`xsel`**, not `xclip` |
| U-02 | hotkey seam | **CLOSED by ADR-04 (2027-01-01)** — designer's act: `docs/decisions/ADR-04 — hotkey seam ruled by design.md`; mechanics stay in `docs/research/U-02 — hotkey registration (Plasma 6).md` |
| U-04 | speaches model pin | **CLOSED by ruling (ADR-03):** no pin on an external service — the leg **probes** `GET {base_url}/v1/models` and names a model from the probed list; detail lives in `docs/decisions/ADR-03 — external-stt-model-probed.md` |
| U-05 | hotkey seam, laptop | **CLOSED (measured 2026-12-31):** laptop session is **X11** (`Xorg` on :0 under lightdm, no `WAYLAND_DISPLAY`, Cinnamon processes). **No package `xgrabkey` exists** (repo `pacman -Ss` empty, AUR RPC empty); the mechanism is the Xlib **`XGrabKey(3)`/`XNextEvent` FFI on system `libX11`** (`extra/libx11` 1.8.14-1, MIT/X11, present on the X session) — no install owed. Known quirk named for the leg's smoke contract (freedesktop bug 99280): F9 press → record starts, F9 release → record stops, no other key's events swallowed |
| U-06 | hotkey seam, desktop | whether Plasma ever fires a key-release event (measured machinery fires on press only); until measured, the desktop leg stays press-toggle |
| U-07 | resident daemon | `utterd` (resident models, socket) + thin hotkey client vs process-per-press model-load tax — shape awaits Dan's word |
| U-08 | start-leg gate | **CLOSED (ruling 2027-01-01, Dan):** no run-marker gate. As long as the start-services button can start the services via `systemctl --user`, that is sufficient. strata-prep is NOT Utter's concern — no edit to it, no marker owed. The floor (CPU-only) is unaffected by strata-prep's stop of speaches/kokoro. |
| U-09 | floor STT owner | Utter's own whisper.cpp ggml floor vs reusing `whisperd`'s socket — one ruling owed |
| U-10 | voice coupling | floor (onnx-community voicepacks) and external (`kokoro-fastapi-cpu:v0.10.0`) are different stacks: per-route voice keys + measured external voice list (`GET /v1/system/voices`) at smoke |
| U-11 | trust line, external STT | speaches container is CUDA-class (`AddDevice=nvidia.com/gpu=all`) — external STT may be *invoked*, never claimed CPU; the "no GPU-class claims" law needs a Utter-wording act |
| U-12 | clipboard staleness | `read-selected` reads the clipboard, not the selection: freshness guard + size cap + speak-last-copied naming — ruling owed |
| U-13 | machine line | the fixture-chain law is Node-shaped (`package.json:11`); Utter's chain is `cargo`-shaped — an instrument-shape act for the repo |
| U-14 | floor asset provisioning + declared assets | how floor assets are obtained (install-time vendoring vs external/configured path) — ruling owed. Declared release asset set stays **undefined** until it lands (ADR-02) |

## Docket addendum 2026-12-31 (act: "So it's a toggle. Don't gate everything at every millimeter step, get to work.")

- **U-06 CLOSED by ruling:** ADR-01 — push-to-talk is a press-toggle on both DEs; the Plasma key-release question retires with the ruling, no measurement owed.
- **U-13 machine line (corrected 2026-12-31):** Utter's chain is **cargo-shaped**, not Zig — `cargo build && cargo test`, golden tests in `tests/golden.rs` attesting pure logic only. Scaffold is std-only Rust (no external crates), committed `0f13dab`, machine line **green** (9/9). The earlier "Zig-shaped / `zig-style-rust-std` / `build.zig`" claim was **phantom content** — that skill does not exist; rustc + cargo are the sole arbiter for this Rust std crate. `Cargo.toml` was never removed; it is tracked. Record lives in `~/Projects/docs/AGENTS/memory.md` (Utter scaffold section), not restated here.

## Docket addendum 2027-01-01 (act: "U-02 -- it's a design problem for the designer. You designed it.")

- **U-02 remainder CLOSED by ADR-04 (designer's act):** the exact command/key question is a design decision owned by the design, not a word owed to Dan. Names, keys (F9, Ctrl+Shift+R — measured unclaimed), the two-surface conflict rule, and the mandatory bind read-back are ruled there; the Shift-bit int stays a candidate guarded by the read-back contract. Ruling detail: `docs/decisions/ADR-04 — hotkey seam ruled by design.md` only.

## Docket addendum 2027-01-01 (act: release ritual ruled — version authority A, assets none yet, test-release tier for everything)

- **Release ritual ruled by ADR-02** (`docs/decisions/ADR-02 — release ritual (cargo-shaped).md`): version authority = `Cargo.toml` `[package] version`; declared asset set **undefined/gated**; test-release tier applies to every release until Dan rules the shape ready. The ritual rides the central AGENTS.md spine — plugin specifics do not apply to Utter. Ruling detail lives in ADR-02 only.
- **U-13 CLOSED by ADR-02:** the instrument-shape act is the ruling doc's machine line — `cargo build` exit 0 + `cargo test` GREEN + committed/pushed tree leads a test release.
- **U-14 born OPEN:** floor asset provisioning and the declared asset set — ruling owed; no asset may be declared, attached, or verified until it lands.

## Docket addendum 2027-01-01 (act: U-08 ruled — no run-marker gate)

- **U-08 CLOSED by ruling (Dan, verbatim: "As long as the start services button can start the services, using systemctl --user, it doesn't matter."):** the run-marker gate on the start leg is DROPPED. The button must be able to start the services via `systemctl --user` — that is the entire gate. The floor (CPU-only) is unaffected by strata-prep's stop of speaches/kokoro (they are the external services, not the floor). strata-prep is NOT Utter's concern — no edit to it, no marker file owned by Utter. Ruling detail: this addendum only.

## Docket addendum 2027-01-02 (act: "Can you write actual Rust this time?" + "commit and push")

- **U-02 seam LANDED (code pass 2027-01-02, commit `a407eb0`):** the ADR-04 contract is now real Rust at `src/seam.rs` (module `seam`), wired as modes `--install-hotkeys` / `--uninstall-hotkeys` (`src/mode.rs`, dispatch in `src/main.rs`, trace beats at `core::trace::call("hotkey-seam", …)`). Machine line measured at HEAD before the commit: `cargo build` exit 0, `cargo test` **21/21 ok** (`tests/golden.rs` carries 12 seam goldens on top of the baseline 9). Honesty boundary per the machine-line law: the chain attests pure-logic shape only — `apply`/`uninstall` compiled as runtime legs but never ran; `.desktop` writes and gdbus/kwriteconfig6 binds on a live system stay gated to Dan's word, and their DE-surface truths are smoke's. Row-syntax receipt (measured 2027-01-02, live `~/.config/kglobalshortcutsrc`): multi-key `_launch` rows separate KEYSEQs with a **literal two-character `\t`**, zero real TAB bytes, claim order = row order — rides `docs/research/U-02 — hotkey registration (Plasma 6).md` (row-syntax addendum), not restated here.
