# Build Report — Utter (authored 2026-12-31)

## Shape landed

- One binary, four modes: `--push-to-talk` (press-toggle per ADR-01), `--read-selected` (speak-last-copied, size cap 4000 chars), `--state`, `--status` (route lights + floor-asset presence guard, loud lines).
- Real subprocess legs on measured tools only: `curl` (external STT/TTS OpenAI-compatible calls), `ffmpeg -f pulse` recorder (SIGINT closes the RIFF), `wl-paste`→`xsel` clipboard detection, `ydotool type` with `YDOTOOL_SOCKET=/run/user/1000/.ydotool_socket` pinned (measured on both machines), `pw-play`→`paplay` playback.
- Floor STT/TTS legs are honest loud lines pointing at the owed vendor acts — no fake seams survive into the shipped tree (observability gate).
- Trace beats (`talk-start`/`talk-stop`/`read-in`/`load`/`unload`) to `~/.local/share/utter/trace.log` — life signs, bounded.

## Toolchain measurement (the gate on any build)

- Desktop: `pacman -Q zig` → `error: package 'zig' was not found`; `which zig` empty.
- Laptop: ssh BatchMode `pacman -Q zig` → same "not found".
- Proposed act (root-class, gated — Dan's word before it runs): `sudo pacman -Syu zig`.

## Proposed floor-asset act (curl installations law — gated, not run)

Once Dan words it, into `~/.local/share/utter/`:
1. `wget -q https://huggingface.co/ggml/whisper-base.en/resolve/main/ggml/whisper-base.en-q5_1.bin` (name pinned per U-04 design intent — awaits ruling)
2. Kokoro-82M q8 ONNX + 28 English voicepacks from `onnx-community/Kokoro-82M-v1.0-ONNX` (exact paths awaiting the U-04/U-09 rulings)

## Honest limit

`build.zig` and the sources are authored but UNATTESTED — no Zig toolchain exists on either machine, so neither the `zig build` chain nor the `pub test` goldens have run. The fixture goldens cover pure logic only (config parse, JSON extract, escape); runtime legs remain smoke territory per the machine-line honesty law.
