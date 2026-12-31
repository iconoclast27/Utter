# Utter Security Policy

**Private, experimental software. No warranty. No public issue channel.** Utter is a personal desktop appliance, developed for local use with Dan as the sole maintainer and ruling authority. There is no security bounty programme, no embargo process, and no promise of timely response. Report problems to Dan directly.

## What Utter touches

- **Speech stays local.** Floor legs (whisper ggml, Kokoro ONNX, `espeak-ng`) run on-machine, CPU-only; nothing is sent anywhere external on a floor leg.
- **External legs talk to Dan's own local services** — speaches at `127.0.0.1:8000` and kokoro-tts at `127.0.0.1:8880` on the desktop, over loopback only. Utter carries no hosted-API route and no network outbound beyond those loopback calls.
- **Clipboard and input bridges** (`wl-paste`/`xclip`, ydotool) are the system's own, invoked, not embedded; typed text lands in the focused window, which is the user's act.
- **Service buttons** drive exactly `systemctl --user start|stop speaches.service kokoro-tts.service` — unit names pinned by the measured quadlets; buttons hidden where the units do not exist.
- **The Sync Vault is never touched** — Utter reads no vault, writes no vault; Sync Vault is not the smoke vault, and is out of the loop entirely.

## Trust boundary

The external STT container is CUDA-class; Utter may *invoke* it but never *claims* CPU on that leg. Foreign processes (GPU-class inference, other agents' models) are measured and routed around, never signaled.
