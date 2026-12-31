# Docket — Utter

Open-by-ruling set for Utter. Do not reopen any row without re-reading it. A ruling is Dan's act; the ruling doc (ADR or dated act) is named by the row once landed.

| Row | Shape | What awaits |
| --- | --- | --- |
| U-01 | laptop measurements | `wl-clipboard`/`xclip`/`ydotool`/default-mic receipts on the laptop — owed before the clipboard/typing legs land |
| U-02 | hotkey seam | exact Plasma/Cinnamon registration files + verification receipts |
| U-03 | Utter release ritual | version authority + tag/verification ritual (the plugin manifest/`main.js` ritual is NOT Utter's) — Dan's act owed |
| U-04 | speaches model pin | whether speaches' served STT model name is pinned or rides config (design intent: rides config) |
| U-05 | hotkey seam, laptop | laptop session type (X11 or Wayland) and `xgrabkey` presence — receipts owed before the hold-`F9` leg lands |
| U-06 | hotkey seam, desktop | whether Plasma ever fires a key-release event (measured machinery fires on press only); until measured, the desktop leg stays press-toggle |
| U-07 | resident daemon | `utterd` (resident models, socket) + thin hotkey client vs process-per-press model-load tax — shape awaits Dan's word |
| U-08 | start-leg gate | `systemctl --user start` vs `strata-prep` law (`Restart=always` revives stopped services): a run marker as the start leg's precondition; exact `strata-prep` edit proposed, gated |
| U-09 | floor STT owner | Utter's own whisper.cpp ggml floor vs reusing `whisperd`'s socket — one ruling owed |
| U-10 | voice coupling | floor (onnx-community voicepacks) and external (`kokoro-fastapi-cpu:v0.10.0`) are different stacks: per-route voice keys + measured external voice list (`GET /v1/system/voices`) at smoke |
| U-11 | trust line, external STT | speaches container is CUDA-class (`AddDevice=nvidia.com/gpu=all`) — external STT may be *invoked*, never claimed CPU; the "no GPU-class claims" law needs a Utter-wording act |
| U-12 | clipboard staleness | `read-selected` reads the clipboard, not the selection: freshness guard + size cap + speak-last-copied naming — ruling owed |
| U-13 | machine line | the fixture-chain law is Node-shaped (`package.json:11`); Utter's chain is `cargo`-shaped — an instrument-shape act for the repo |
