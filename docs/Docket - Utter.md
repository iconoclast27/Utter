# Docket — Utter

Open-by-ruling set for Utter. Do not reopen any row without re-reading it. A ruling is Dan's act; the ruling doc (ADR or dated act) is named by the row once landed.

| Row | Shape | What awaits |
| --- | --- | --- |
| U-01 | laptop measurements | **CLOSED (measured 2026-12-31, ssh BatchMode to `danf@lt43wc01.local`):** clipboard = `xsel` present, `xclip` absent (`wl-paste` present but X11 session — inert); `ydotool 1.0.4-4` installed, `ydotool.service` active, `ydotoold` running; PipeWire default source `alsa_input.pci-0000_00_1f.3.analog-stereo`; `pw-play`/`paplay`/`espeak-ng` present. Clipboard leg's X11 tool is **`xsel`**, not `xclip` |
| U-02 | hotkey seam | exact Plasma/Cinnamon registration files + verification receipts |
| U-03 | Utter release ritual | version authority + tag/verification ritual (the plugin manifest/`main.js` ritual is NOT Utter's) — Dan's act owed |
| U-04 | speaches model pin | whether speaches' served STT model name is pinned or rides config (design intent: rides config) |
| U-05 | hotkey seam, laptop | **CLOSED (measured 2026-12-31):** laptop session is **X11** (`Xorg` on :0 under lightdm, no `WAYLAND_DISPLAY`, Cinnamon processes). **No package `xgrabkey` exists** (repo `pacman -Ss` empty, AUR RPC empty); the mechanism is the Xlib **`XGrabKey(3)`/`XNextEvent` FFI on system `libX11`** (`extra/libx11` 1.8.14-1, MIT/X11, present on the X session) — no install owed. Known quirk named for the leg's smoke contract (freedesktop bug 99280): F9 press → record starts, F9 release → record stops, no other key's events swallowed |
| U-06 | hotkey seam, desktop | whether Plasma ever fires a key-release event (measured machinery fires on press only); until measured, the desktop leg stays press-toggle |
| U-07 | resident daemon | `utterd` (resident models, socket) + thin hotkey client vs process-per-press model-load tax — shape awaits Dan's word |
| U-08 | start-leg gate | `systemctl --user start` vs `strata-prep` law (`Restart=always` revives stopped services): a run marker as the start leg's precondition; exact `strata-prep` edit proposed, gated |
| U-09 | floor STT owner | Utter's own whisper.cpp ggml floor vs reusing `whisperd`'s socket — one ruling owed |
| U-10 | voice coupling | floor (onnx-community voicepacks) and external (`kokoro-fastapi-cpu:v0.10.0`) are different stacks: per-route voice keys + measured external voice list (`GET /v1/system/voices`) at smoke |
| U-11 | trust line, external STT | speaches container is CUDA-class (`AddDevice=nvidia.com/gpu=all`) — external STT may be *invoked*, never claimed CPU; the "no GPU-class claims" law needs a Utter-wording act |
| U-12 | clipboard staleness | `read-selected` reads the clipboard, not the selection: freshness guard + size cap + speak-last-copied naming — ruling owed |
| U-13 | machine line | the fixture-chain law is Node-shaped (`package.json:11`); Utter's chain is `cargo`-shaped — an instrument-shape act for the repo |
