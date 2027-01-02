# Utter — Design Doc

Status line: the design is settled at the shape below; open rows live in `docs/Docket - Utter.md` (U-01…U-13). The measured world and receipts ride `docs/Tasking Plan — Utter.md` while it remains; when mined, it is deleted against this doc.

## The shape

One **Rust + GTK4 (`gtk4-rs`) app**, same artifact on Garuda Cinnamon (laptop) and Garuda Mokka (desktop). It either works on a machine or it doesn't — no thin-client split. The Tauri/webview shell is retired: the hotkey seam went DE-level, so a web layer buys nothing.

Three modes in one binary:
- `utter` — the panel: service buttons, route lights, settings.
- `utterd` — resident daemon: floor models loaded once, behind a socket (the `whisperd` precedent on the desktop).
- `utter --push-to-talk` / `utter --read-selected` — thin hotkey clients that signal the daemon (no model-load tax per press).

## Verbs

- **push-to-talk** — laptop (Cinnamon, X11): hold `F9`, release ends the recording, via `XGrabKey`/`XNextEvent` FFI on system `libX11` (X11-session-only; no such package exists — the mechanism is the Xlib grab, U-05's receipt). Desktop (Mokka, Plasma Wayland): press-toggle — first press starts, second stops, auto-repeat suppressed ~300 ms. Default mic (PipeWire default device), WAV → STT (floor or speaches) → transcript **typed into the focused window** via ydotool.
- **read-selected** — `Ctrl+Shift+R`, single press on both DEs: clipboard text (runtime detect: `wl-paste` Wayland / `xsel` or `xclip -sel clip` X11 — laptop measured to carry `xsel`, not `xclip`, U-01's receipt) → TTS (floor Kokoro or external kokoro-tts) → played through PipeWire on that machine. Honest name: *speak-last-copied* — freshness guard + size cap owed (U-12).

## Legs (named observable contracts)

1. **load / install seam** — declared floor asset set present under `~/.local/share/utter/` (completion guard over the whole set; loud notice on install failure; folders before writes; never a silent skip).
2. **floor STT** — WAV in → transcript out, whisper.cpp FFI on `base.en-q5_1` ggml (57 MB), CPU int8.
3. **floor TTS** — text → phonemes (`espeak-ng` subprocess) → Kokoro-82M q8 ONNX (92 MB) + voicepack → 24 kHz audio, CPU.
4. **external STT leg** — `POST {base_url}/audio/transcriptions` to speaches; a failing external leg is a loud line, never a silent fall-back. Model naming ruled at `docs/decisions/ADR-03 — external-stt-model-probed.md`.
5. **external TTS leg** — `POST {base_url}/audio/speech` to kokoro-tts; same fail rule.
6. **service buttons** — `systemctl --user start|stop speaches.service|kokoro-tts.service` (exact quadlet unit names); buttons hidden where the units do not exist; no run-marker gate on the start leg — the button must be able to start the services via `systemctl --user` (U-08 ruled — docket addendum 2027-01-01).
7. **mic leg** — PipeWire default device per machine; cutoff per-DE per the verbs above.
8. **active-window typing leg** — ydotool types into the focused window at type-time; daemon socket measured on both machines at `/run/user/1000/.ydotool_socket` (not ydotool's own default) — the client half must set `YDOTOOL_SOCKET` explicitly, verified at smoke by a real typed string, never assumed; newline-paste rule owed.
9. **clipboard leg** — runtime session detection: Wayland → `wl-paste`, X11 → `xsel`/`xclip` (measured world: laptop has `xsel`, no `xclip`); missing reader is a loud line naming what to install, never a silent fallback.
10. **hotkey seam** — DE-level registration launching the thin clients (per-DE shapes above). Desktop (Plasma 6) install-time registration mechanism: `docs/research/U-02 — hotkey registration (Plasma 6).md` (seam confirmed live; laptop shape unchanged — U-05). Ruled by ADR-04 (designer's act: names, keys, conflict rule, read-back contract). **Landed 2027-01-02** as the `seam` module (`src/seam.rs`) with `--install-hotkeys` / `--uninstall-hotkeys` modes; machine line green (`cargo build` exit 0, `cargo test` 21/21). Detail lives in the research doc; the leg carries the status line only.
11. **unload** — exit without orphaning the mic recorder or the ydotool stream.

## Floor assets

`ggml-base.en-q5_1.bin` (whisper.cpp, 57 MB) + Kokoro-82M-v1.0-ONNX q8 (`kokoro-v1.0-quant.onnx`, 92 MB) + English voicepacks + `voices.json`. Vendored at install time into `~/.local/share/utter/`, presence-verified. `espeak-ng` is a system dependency (subprocess), never in-tree.

## Config (per machine, `~/.config/utter/config.toml`)

```toml
[stt]
route    = "external"            # desktop default; laptop: "floor"
base_url = "http://127.0.0.1:8000/v1"

[tts]
route    = "external"            # desktop default; laptop: "floor"
base_url = "http://127.0.0.1:8880/v1"
voice    = "af_heart"            # per-route voice keys owed (U-10)
speed    = 1.0
```

## Machine line and trust

- Machine line is `cargo`-shaped (the Node fixture-chain law does not transfer as written — U-13): pure-logic attestation only; runtime, DE-surface, and API-surface truths are smoke's. Life-signs beats (load, vendor seam, call legs, unload) ride a `core/trace.rs`-shape.
- Floor legs are CPU-only. The external STT container is CUDA-class: Utter may *invoke* speaches, never claim CPU on that leg (U-11). No GPU-class claims in Utter. Vault law and Strata serving ports stay out of the loop.
