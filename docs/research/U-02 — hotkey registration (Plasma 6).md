# U-02 — Utter's install-time hotkey registration contract (Plasma 6)

Status line: research findings for the U-02 remainder — the single home for the desktop (Plasma 6) registration mechanism (the design doc and docket carry status lines and pointers, never the detail). The U-02 ruling landed by ADR-04 (`docs/decisions/ADR-04 — hotkey seam ruled by design.md` — designer's act, 2027-01-01); this doc carries the mechanics, not the ruling. Implementing the installer leg on any live system stays gated to Dan's word.

Source: 2027-01-01 research on the Garuda Mokka desktop (Plasma 6.8, Wayland). All facts measured on this box or quoted verbatim from KDE sources, cited below.

## The seam (verified live)

The DE-level command-launch seam is the **`[services][<storage-id>.desktop]` group in `~/.config/kglobalshortcutsrc`**, with a `_launch=<KEYSEQ>` key. This is NOT the `[plasmashell]` QAction-bound mechanism that `plasma6.0-remove-old-shortcuts` strips — the `[services]` group persists.

Verified on the running system:
- 7 live `[services]` examples in `~/.config/kglobalshortcutsrc` (lines 312–334): `firefox.desktop`, `io.speedofsound.SpeedOfSound.desktop`, `net.local.dictate-live.fish.desktop`, `net.local.dictate.desktop`, `net.local.resetip.desktop`, `obsidian.desktop`, `org.kde.plasma.emojier.desktop`, `qwencode.desktop`.
- Each matching `.desktop` file lives in `~/.local/share/applications/` and carries `X-KDE-GlobalAccel-CommandShortcut=true` (verified: `net.local.dictate.desktop`, `net.local.resetip.desktop`).
- The desktop files are persistent user config — present in btrfs snapshots at `/home/.snapshots/@home.2026…/danf/.local/share/applications/`.
- The working toggles are app-side scripts, e.g. `~/.local/bin/dictate` (fish; `pw-record` → speaches STT → ydotool inject) and `~/.local/bin/dictate-live.fish` (toggle streaming dictation, Super+/). The keybinding merely launches them.

## The mechanism — 3 steps (verified tool availability + KDE source)

### 1. The `.desktop` file — written by the app at install time

A valid Desktop Entry (freedesktop spec), placed at the correct XDG location — resolved at install, not hardcoded:
- `/usr/share/applications/` for a system install
- `~/.local/share/applications/` for a user install

```ini
[Desktop Entry]
Type=Application
Name=Utter
Exec=<absolute path to the thin client, expanded>
Icon=utter
NoDisplay=true
StartupNotify=false
X-KDE-GlobalAccel-CommandShortcut=true
```

Requirements the installer must enforce:
- **`Exec` is absolute and expanded** — never `~`. VERIFIED: `desktop-file-validate ~/.local/share/applications/net.local.dictate.desktop` prints `error: value "~/.local/bin/dictate" for key "Exec" in group "Desktop Entry" contains a reserved character '~' outside of a quote`. The existing working files are **invalid per the freedesktop spec** (KWin expands `~` at launch, but relying on it is fragile and fails validation). The real installer must resolve the install prefix to an absolute path.
- **`X-KDE-GlobalAccel-CommandShortcut=true` present** — this is what makes KWin treat the file as a command-shortcut component rather than an app launcher.
- **`Name`/`Exec` are the single source of truth** — no duplicate/parallel definition elsewhere.

### 2. The binding — written via the config API, not file surgery

```bash
kwriteconfig6 --file kglobalshortcutsrc \
  --group services --group <storage-id>.desktop \
  --key _launch <KEYSEQ>
```
`<storage-id>` is the desktop file's storage ID (`net.local.utter.desktop`), matching what `KService::serviceByStorageId` resolves.

### 3. The live apply — the part that actually works on Plasma 6

On Plasma 6 the shortcut service runs inside KWin and reads `kglobalshortcutsrc` only at login — a plain file edit (even with `kwriteconfig6 --notify`) does **not** apply the binding live. The live-apply call is `setForeignShortcutKeys`:

```bash
gdbus call --session --dest org.kde.kglobalaccel \
  --object-path /kglobalaccel \
  --method org.kde.KGlobalAccel.setForeignShortcutKeys \
  "['<component_unique>', '_launch', '', '']" \
  "[[<KEYCODE>, 0, 0, 0],]"
```

- `<component_unique>` is the underscore form (`net_local_utter_desktop`) — this is what `allComponents` reports and what the daemon matches.
- **Four integers per key, always** — a shorter list can abort `kwin_wayland` (KDE bug 524700).
- Modifier folded into the single Qt key value: Meta `268435456` (0x10000000), Shift `33554432` (0x02000000), F-keys `16777216 + (n-1)` (F9 = `16777224`). Example: `Meta+B` = `268435522`.
- `setForeignShortcutKeys` (not `setShortcutKeys`) — it emits `yourShortcutsChanged` so KWin refreshes live. This is the call System Settings makes on "Apply".
- **Read the key back afterward** — a wrong action name fails silently (prints `()` either way):

```bash
gdbus call --session --dest org.kde.kglobalaccel \
  --object-path /kglobalaccel \
  --method org.kde.KGlobalAccel.shortcutKeys \
  "['<component_unique>', '_launch', '', '']"
```

## Key-int conventions (measured 2027-01-01, live daemon `getGlobalShortcutsByKey`)

The daemon's key ints (what `setForeignShortcutKeys` takes and compares) are measured, not recalled:

- F-key base `0x01000000 + (n-1)` — F9 = `16777224`; letters = uppercase ASCII (R = `82`, B = `66`).
- Ctrl bit `0x100` (hits: `F9+0x100`→Hibernate, `F12+0x100`→PowerDown, both `org_kde_powerdevil` defaults claimed `Ctrl+F9`/`Ctrl+F12`); Meta bit `0x10000000` (hit: `65+0x100+0x10000000`→plasmashell next-activity, default `Meta+Ctrl+A`). Consistent with the KDE-source values the Mechanism section quotes (Meta `268435456`, `Meta+B = 268435522`).
- Shift bit **not pinned by a hit** — no claimed `Shift+` combo in the queryable set returns; the X11-modifier sibling of `Ctrl=0x100` is `Shift=0x200`, so `Ctrl+Shift+R` = `850` is a *candidate*. The bind's read-back (above) is the verify beat: a bind is not done until `shortcutKeys` shows the key.
- Design keys measured UNCLAIMED: `getGlobalShortcutsByKey(16777224)` and `getGlobalShortcutsByKey(850)` both return empty (2027-01-01).

## Conflict detection

`isGlobalShortcutAvailable(in i key, in s component, out b)` is the DBus query for whether a chosen key is free for the given component. Use it before binding — if another component owns the key, either pick a free key or surface the conflict. Do **not** silently clobber. Measured caveat (2027-01-01): the D-Bus queries (`getGlobalShortcutsByKey`, `isGlobalShortcutAvailable`) see only registered Qt components — the `[services][*.desktop]` file bindings are invisible to them. Conflict detection must ALSO scan the literal `_launch=` key-sequence strings in `kglobalshortcutsrc`.

## Uninstall cleanup

Remove the `.desktop` file, delete the `[services][<storage-id>.desktop]` group/key from `kglobalshortcutsrc`, and clear the binding by sending an **empty list** via `setForeignShortcutKeys` (`@a(ai) []`, not a zero key — Plasma 6.6+ stores a zero key as live).

## Verified interface methods (org.kde.kglobalaccel, session bus, Plasma 6.8)

`allComponents`, `allMainComponents`, `allActionsForComponent`, `action`, `actionList`, `shortcut`, `shortcutKeys`, `defaultShortcut`, `defaultShortcutKeys`, `getComponent`, `setShortcut`, `setShortcutKeys`, `setForeignShortcut`, `setForeignShortcutKeys`, `setInverseShortcutActions`, `setInactive`, `doRegister`, `unRegister`, `activateGlobalShortcutContext`, `getGlobalShortcutsByKey`, `globalShortcutsByKey`, `isGlobalShortcutAvailable`, `globalShortcutAvailable`, `unregister`, `blockGlobalShortcuts`.

## Install-time discipline the app must handle

- **Idempotency:** install safe to re-run; overwrite the same `.desktop` + binding deterministically.
- **No runtime fetches / no post-install shell:** the binding is a static install-time fact.
- **No silent skip:** the `.desktop` write + binding apply are verified (read-back), not assumed.

## Caveats (measured, not assumed)

- File-based command shortcuts (`[services][*.desktop]`) are NOT Qt components — `allActionsForComponent` returns `(@aas [],)` and `shortcutKeys` returns `(@a(ai) [],)` for them (verified: `net_local_dictate_desktop`, `net_local_resetip_desktop`, `obsidian_desktop`). They are read by KWin's global accelerator directly from `kglobalshortcutsrc`.
- `qdbus` cannot pass the `a(ai)` argument — use `gdbus`, `busctl`, or Python's `dbus` module.
- The existing `.desktop` files are invalid per `desktop-file-validate` (`~` in `Exec`). The app's installer must produce a spec-valid file.
- No DE-level `reconfigure`/restart is needed for the shortcut itself — `setForeignShortcutKeys` applies it live. (`kwin --reconfigure`/`qdbus org.kde.KWin /KWin reconfigure` is for `kwinrc` settings, not global shortcuts.)

## Two things the installer needs from configuration at install time

The **thin-client command** (absolute path) and the **chosen key sequence** — both resolved by the installer, not hardcoded into a scaffold. Nothing in this doc authorizes registering a shortcut on any live system; that is the installer's act under Dan's ruling.

## Sources

- KDE Discuss — "Plasma 6 method to refresh kglobalaccel shortcuts?" (RedBearAK, 2024/2026): `setForeignShortcutKeys`, 4-ints-per-key (bug 524700), underscore component uniques, read-back, empty-list-to-clear (Plasma 6.6+).
- KDE Discuss — "Configuring Kwin shortcuts without using System Settings" (RedBearAK, 2025-10-12): same mechanism, KWin's own actions.
- `~/.config/kglobalshortcutsrc` and `~/.local/share/applications/*.desktop` (measured on this box, 2027-01-01): the live `[services]` seam and its exact syntax.
- `gdbus introspect --session --dest org.kde.kglobalaccel --object-path /kglobalaccel` (measured on this box): full interface method list above.
- `desktop-file-validate` (measured on this box): `~` reserved-character error in `Exec`.

## Row syntax addendum (measured on this box, 2027-01-02)

- `grep` for a real TAB byte in any `_launch` row: **0 matches** — multi-key rows
  separate KEYSEQs with a **literal two-character `\t`** (backslash + t), not a
  real tab. Verbatim live row at line 331: `_launch=Meta+.\tMeta+;\tMeta+Ctrl+Alt+Shift+Space`
  (claim order = row order: `Meta+.`, `Meta+;`, full).
- Backslashes are doubled in rows: `Meta+\` stored as `_launch=Meta+\\`.
- Implication for the seam: the conflict scan must normalize the literal `\t`
  before splitting (`seam.rs` `scan_claims`, `field.replace("\\t", "\t")`), and
  fixtures must carry the literal escape to be faithful.
