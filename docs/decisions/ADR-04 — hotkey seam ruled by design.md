# ADR-04: the U-02 hotkey-seam remainder is ruled by design — the designer's act

Dan's act, verbatim (2027-01-01): *"U-02 -- it's a design problem for the designer.  You designed it."*

The U-02 remainder — "ruling on the exact command/key and authorization to implement" — is not an open question awaiting a further word: it is a design decision owned by the design itself. The design answers it, below. The mechanism (how a Plasma 6 command-shortcut is written and applied live) is not restated here: it lives in `docs/research/U-02 — hotkey registration (Plasma 6).md` — this ADR carries the ruling, the research doc carries the mechanics.

## The design ruling

1. **Two registrations, one per thin client** — each an XDG command-shortcut `.desktop` at the user-install location, spec-valid (`desktop-file-validate` clean, `Exec` absolute and expanded at install time, never `~`):
   - `net.local.utter-push-to-talk.desktop` (component unique `net_local_utter-push-to-talk_desktop`) — `Exec` = absolute path of the installed `utter` binary + `--push-to-talk`
   - `net.local.utter-read-selected.desktop` — `Exec` = absolute path of the installed `utter` binary + `--read-selected`
   Binary location at install: `~/.local/bin/utter` (the installer ships one binary; the thin clients are modes of it, per the design doc's three-modes shape).
2. **Keys are the verbs' keys, not new keys** — the design doc already named them for both DEs: `F9` push-to-talk, `Ctrl+Shift+R` read-selected (single press; toggle semantics ruled by ADR-01). On Plasma they become DE-level registrations launching the thin clients. Measured unclaimed on this box (2027-01-01): no `_launch` value in `kglobalshortcutsrc` binds either key alone, and the live daemon returns no owner for either key-int (receipts in the research doc).
3. **Key-ints are measured, never recalled** — the daemon's encoding, the receipts, and the still-unpinned Shift bit ride the research doc's "Key-int conventions (measured 2027-01-01)" section (`docs/research/U-02 — hotkey registration (Plasma 6).md`); the `Ctrl+Shift+R` int stays the installer's *candidate* there, and the design rules that the bind's read-back (`shortcutKeys` after `setForeignShortcutKeys`) is a mandatory verify beat: a bind is not done until the read-back shows the key, so a wrong int cannot survive the contract.
4. **Conflict detection spans two surfaces** — measured: `getGlobalShortcutsByKey`/`isGlobalShortcutAvailable` see only registered Qt components, NOT the `[services][*.desktop]` file bindings. The installer must check BOTH: the D-Bus query and a literal scan of every `_launch=` value in `kglobalshortcutsrc` (key-sequence strings). A claimed key is surfaced loudly with its owner — never silently clobbered (research doc rule, kept).
5. **Idempotent install, explicit uninstall** — per the research doc's install-time discipline; re-running the installer overwrites the same two files and re-applies the same bindings deterministically.

This closes **U-02**: the seam, the names, the keys, and the verification contract are now ruled. Implementing the installer leg (code that writes `.desktop` files and applies bindings on any live system) stays gated: code, commits, pushes await Dan's word as always — the ADR rules the design, not the act of registering anything on a live machine.
