# Utter

**Utter is the desktop speech organ — CPU-only English STT and TTS, one binary, both directions of the speech ↔ text boundary.** He carries sound in and text out, and text out and sound in. He does not think, remember, or hold opinions about the words he carries. The mythology is the contract: a speech appliance with a queue, not a conversationalist.

Desktop app (Rust + GTK4), local-first, same artifact on Garuda Cinnamon (laptop) and Garuda Mokka (desktop). Nothing to do with Bragi: Bragi is Obsidian-only, no overlap, no shared doctrine.

## Current status

**Born, unbuilt.** The repo exists; no code, no assets, no release exists yet. The design and open rows live in:

- `docs/Tasking Plan — Utter.md` — the design carrier
- `docs/Docket - Utter.md` — the open-by-ruling set (U-01…U-13)

Two verbs, both global: **push-to-talk** (mic → STT → transcript typed into the focused window) and **read-selected** (clipboard → TTS → PipeWire playback). Floor assets (`base.en-q5_1` whisper + Kokoro-82M q8) are always available; the external legs (speaches, kokoro-tts) are wired on the desktop only.

## Release discipline

Dan's act only: no version bump, tag, release, commit, or push without written authorization. See `CONTRIBUTING.md`.
