# Utter — Contributing and Conventions

Utter is Dan's project: Dan is the sole authority. The executor measures, proposes, and waits. Nothing moves without written authorization — no code, asset, install, commit, push, version, or tag on an agent's own word.

## Ways of working (Utter-shaped)

- **Measurement:** every citation measured at the HEAD it names (`git -C Utter …`, `systemctl --user …`, `git ls-remote`) — never remembered. A claim carries the measurement in hand; re-measure to correct.
- **Machine-line honesty:** the chain is `cargo`-shaped (`cargo build`, `cargo test` — the Node fixture-chain law does not transfer as written, U-13). It attests pure-logic shape only; runtime, DE-surface, and API-surface truths are smoke's. Fake seams are fixture territory and never survive into the shipped tree.
- **Observable contracts:** each leg names what must be observed at the surface; smoke reports PASS/FAIL rows quoting the observation itself. Smoke that can only measure presence gates nothing.
- **Life-signs:** a shipped shape grows bounded trace beats — load, vendor seam, call legs, unload — terse signs, not logs, in a `core/trace.rs`-shape.
- **Root law:** package installs (`pacman`) and any root-needing step are *proposed* — exact command, exact target — and run only on Dan's word.
- **Release ritual:** Utter's own ritual is owed as an act before any release is treated as a buildable ritual (U-03). Tags immutable; GitHub graph parentless; `gh release create` tags GitHub only, the local tag is owed separately.
- **Docs canon:** design law in `docs/Utter — Design Doc.md`; open rows in `docs/Docket - Utter.md`; rulings live in ADRs (numbering restarts at 01 for this repo), never restated elsewhere — pointers only.
