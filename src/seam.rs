//! Hotkey seam — leg 10 of the design doc, ruled by ADR-04.
//!
//! The registration contract (names, keys, conflict rule, read-back) rides
//! ADR-04; the DE mechanics ride `docs/research/U-02 — hotkey registration
//! (Plasma 6).md`. This module carries the builders and the runtime legs:
//! pure plan/parse/conflict logic attests on the machine line, while
//! `apply`/`uninstall` are real runtime legs — gdbus/kwriteconfig6 execute
//! only when Dan runs the installer mode on a live system.

use std::path::PathBuf;

use crate::legs::Plan;

/// The two thin-client registrations (ADR-04 ruling item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    PushToTalk,
    ReadSelected,
}

/// The whole declared registration set — completion guards cover the set.
pub const CLIENTS: [Client; 2] = [Client::PushToTalk, Client::ReadSelected];

impl Client {
    /// Storage ID = the `.desktop` file name.
    pub fn storage_id(&self) -> String {
        match self {
            Client::PushToTalk => "net.local.utter-push-to-talk.desktop",
            Client::ReadSelected => "net.local.utter-read-selected.desktop",
        }
        .to_string()
    }

    /// Component unique = storage-ID dots as underscores (what `allComponents`
    /// reports and what the daemon matches — research doc).
    pub fn component_unique(&self) -> String {
        self.storage_id().replace(".", "_")
    }

    /// The mode this thin client launches (design doc three-modes shape).
    pub fn mode_arg(&self) -> String {
        match self {
            Client::PushToTalk => "--push-to-talk",
            Client::ReadSelected => "--read-selected",
        }
        .to_string()
    }

    /// The verbs' keys, ruled by ADR-04 (item 2): F9, Ctrl+Shift+R.
    pub fn keyseq(&self) -> String {
        match self {
            Client::PushToTalk => "F9",
            Client::ReadSelected => "Ctrl+Shift+R",
        }
        .to_string()
    }

    pub fn display_name(&self) -> String {
        match self {
            Client::PushToTalk => "Utter Push-to-talk",
            Client::ReadSelected => "Utter Read-selected",
        }
        .to_string()
    }

    /// The `kglobalshortcutsrc` header this client's rows live under.
    pub fn header(&self) -> String {
        format!("[services][{}]", self.storage_id())
    }

    /// Spec-valid `.desktop` text: `Exec` absolute + expanded, never `~`
    /// (ADR-04 item 1; the measured `desktop-file-validate` `~` rejection
    /// is the guard that ships).
    pub fn desktop_text(&self, bin: &str) -> Result<String, String> {
        if bin.is_empty() || !bin.starts_with('/')
            || bin.contains("~") || bin.contains(" ")
            || bin.contains("\t") || bin.contains("\n")
        {
            return Err("Exec binary must be an absolute, expanded path (no '~')".to_string())
        }
        Ok(format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec={} {}\nIcon=utter\nNoDisplay=true\nStartupNotify=false\nX-KDE-GlobalAccel-CommandShortcut=true\n",
            self.display_name(),
            bin,
            self.mode_arg(),
        ))
    }

    /// Bind the text binding: `[services][<storage-id>]` `_launch` group/key
    /// via the config API, not file surgery (research doc step 2).
    pub fn bind_plan(&self) -> Plan {
        Plan::new("kwriteconfig6")
            .arg("--file")
            .arg("kglobalshortcutsrc")
            .arg("--group")
            .arg("services")
            .arg("--group")
            .arg(self.storage_id())
            .arg("--key")
            .arg("_launch")
            .arg(self.keyseq())
    }

    /// Live-apply (research doc step 3): `setForeignShortcutKeys`, four ints
    /// per key always (KDE bug 524700 — a short list can abort kwin).
    pub fn apply_plan(&self) -> Result<Plan, String> {
        let key = key_int(&self.keyseq())?;
        Ok(
            Plan::new("gdbus")
                .args(APPLY_PREFIX)
                .arg(dbus_action(self.component_unique()))
                .arg(format!("[[{}, 0, 0, 0],]", key))
        )
    }

    /// Read-back (ADR-04 item 3: mandatory verify beat — a bind is not done
    /// until the read-back shows the key).
    pub fn readback_plan(&self) -> Plan {
        Plan::new("gdbus")
            .args(READBACK_PREFIX)
            .arg(dbus_action(self.component_unique()))
    }

    /// Clear binding on uninstall: empty list, never a zero key.
    pub fn clear_plan(&self) -> Plan {
        Plan::new("gdbus")
            .args(APPLY_PREFIX)
            .arg(dbus_action(self.component_unique()))
            .arg("[]")
    }

    /// Advisory D-Bus conflict probe before binding (ADR-04 item 4, surface
    /// two): `isGlobalShortcutAvailable(key, component)` — blind to `[services]`
    /// file bindings, so the file scan below is the other surface.
    pub fn probe_plan(&self) -> Result<Plan, String> {
        let key = key_int(&self.keyseq())?;
        Ok(
            Plan::new("gdbus")
                .args(PROBE_PREFIX)
                .arg(key.to_string())
                .arg(self.component_unique())
        )
    }

    /// Claims colliding with this client's key (ADR-04 item 4, surface one):
    /// literal `_launch=` scan of `kglobalshortcutsrc`. Claims under our own
    /// storage id are our re-registration — idempotency, not conflict.
    pub fn conflicts_for(&self, text: &str) -> Vec<Claim> {
        let own = self.header();
        let want = match key_int(&self.keyseq()) {
            Ok(k) => k,
            Err(_) => { return Vec::new() }
        };
        let mut hits: Vec<Claim> = Vec::new();
        for c in scan_claims(text) {
            if c.group == own {
                continue;
            }
            match key_int(&c.keyseq) {
                Ok(k) => {
                    if k == want {
                        hits.push(c)
                    }
                }
                Err(_) => (),
            }
        }
        hits
    }
}

/// Shared gdbus invocation prefixes.
const APPLY_PREFIX: [&str; 8] = [
    "call", "--session", "--dest", "org.kde.kglobalaccel",
    "--object-path", "/kglobalaccel", "--method",
    "org.kde.KGlobalAccel.setForeignShortcutKeys",
];
const READBACK_PREFIX: [&str; 8] = [
    "call", "--session", "--dest", "org.kde.kglobalaccel",
    "--object-path", "/kglobalaccel", "--method",
    "org.kde.KGlobalAccel.shortcutKeys",
];
const PROBE_PREFIX: [&str; 8] = [
    "call", "--session", "--dest", "org.kde.kglobalaccel",
    "--object-path", "/kglobalaccel", "--method",
    "org.kde.KGlobalAccel.isGlobalShortcutAvailable",
];

/// `['<component-unique>', '_launch', '', '']` — the GVariant action form.
fn dbus_action(component_unique: String) -> String {
    format!("['{}', '_launch', '', '']", component_unique)
}

/// Key-int encoding — the daemon's language, receipts measured 2027-01-01
/// (research doc "Key-int conventions"): F-key base `0x01000000 + (n-1)`,
/// letters = uppercase ASCII, Ctrl `0x100`, Meta `0x10000000`. Shift
/// `0x200` is the X11-modifier sibling — a *candidate* pinned by the bind
/// read-back contract (ADR-04 item 3); Alt `0x400` is unused by design keys.
pub const KEY_SPECIAL: u32 = 0x0100_0000;
pub const KEY_CTRL: u32 = 0x100;
pub const KEY_SHIFT: u32 = 0x200;
pub const KEY_ALT: u32 = 0x400;
pub const KEY_META: u32 = 0x1000_0000;

/// Encode a KEYSEQ string ("F9", "Ctrl+Shift+R") into the daemon's key int.
/// Unparseable bases (punctuation like `Meta+/`, arrow words) error — an
/// uncomparable claim never matches.
pub fn key_int(keyseq: &str) -> Result<u32, String> {
    let mut parts: Vec<&str> = Vec::new();
    for tok in keyseq.split('+') {
        let t = tok.trim();
        if !t.is_empty() {
            parts.push(t)
        }
    }
    if parts.is_empty() {
        return Err("empty key sequence".to_string())
    }
    let base = parts[parts.len() - 1];
    let mut mods: u32 = 0;
    for m in &parts[..parts.len() - 1] {
        mods += match *m {
            "Ctrl" => KEY_CTRL,
            "Shift" => KEY_SHIFT,
            "Alt" => KEY_ALT,
            "Meta" => KEY_META,
            other => return Err(format!("unknown modifier: {}", other)),
        }
    }
    let key: u32 =
        if base.len() >= 2 && base[0..1] == *"F" && base[1..].parse::<u32>().is_ok() {
            let n = base[1..].parse::<u32>().unwrap_or(0);
            if n < 1 {
                return Err(format!("F0 is not a key: {}", base))
            }
            KEY_SPECIAL + n - 1
        } else if base.len() == 1 && (
            (base[0..1] >= *"A" && base[0..1] <= *"Z")
            || (base[0..1] >= *"a" && base[0..1] <= *"z")
        ) {
            if base[0..1] >= *"a" {
                (base.as_bytes()[0] - 32).into()
            } else {
                base.as_bytes()[0].into()
            }
        } else if base == "Space" {
            32
        } else {
            return Err(format!("unparseable base key: {}", base))
        };
    Ok(key + mods)
}

/// One claimed binding row from `kglobalshortcutsrc` (group header line +
/// key name + one KEYSEQ from its tab-separated value).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub group: String,
    pub name: String,
    pub keyseq: String,
}

/// Scan the whole `kglobalshortcutsrc` text into `_launch` claims (ADR-04
/// item 4: the D-Bus queries are blind to `[services][*.desktop]` file
/// bindings, so the literal text is the second conflict surface). Row
/// syntax measured 2027-01-01: `_launch=KEYSEQ`, multi-key rows tab-
/// separated.
pub fn scan_claims(text: &str) -> Vec<Claim> {
    let mut claims: Vec<Claim> = Vec::new();
    let mut group = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if !line.is_empty() && line.starts_with("[") {
            group = line.to_string()
        } else if !line.is_empty() && !line.starts_with("#") {
            match line.find("=") {
                Some(eq) => {
                    if eq > 0 {
                        let name = line[..eq].trim();
                        if name == "_launch" {
                            // Multiple KEYSEQs: the live file writes the separator
                            // as a literal two-char `\t` (measured 2027-01-02:
                            // grep finds no real tab in any _launch row), while a
                            // real tab is also tolerated.
                            let rest = &line[eq + 1..];
                            let field = match rest.find(",") {
                                Some(end) => &rest[..end],
                                None => rest,
                            };
                            for seq in field.replace("\\t", "\t").split("\t") {
                                let s = seq.trim();
                                if !s.is_empty() {
                                    claims.push(Claim {
                                        group: group.to_string(),
                                        name: name.to_string(),
                                        keyseq: s.to_string(),
                                    })
                                }
                            }
                        }
                    }
                }
                None => (),
            }
        }
    }
    claims
}

/// Maximal digit runs in a gdbus reply — the read-back parse.
pub fn parse_ints(reply: &str) -> Vec<u32> {
    let mut ints: Vec<u32> = Vec::new();
    let mut digits = String::new();
    for c in reply.chars() {
        if c >= '0' && c <= '9' {
            digits = format!("{}{}", digits, c)
        } else if !digits.is_empty() {
            ints.push(digits.parse::<u32>().unwrap_or(0));
            digits = String::new()
        }
    }
    if !digits.is_empty() {
        ints.push(digits.parse::<u32>().unwrap_or(0))
    }
    ints
}

/// Is an `isGlobalShortcutAvailable` reply a definite free (not taken), a
/// definite taken, or unreadable (advisory only)? `Some(taken)`.
pub fn probe_taken(reply: &str) -> Option<bool> {
    let t = reply.trim();
    if t.contains("true") {
        Some(false)
    } else if t.contains("false") {
        Some(true)
    } else {
        None
    }
}

/// Where `.desktop` files live: `XDG_DATA_HOME` else `~/.local/share`,
/// + `applications/` (resolved at install, not hardcoded — research doc).
pub fn desktop_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or(PathBuf::from("~"));
            home.join(".local").join("share")
        });
    base.join("applications")
}

/// Where `kglobalshortcutsrc` lives: `XDG_CONFIG_HOME` else `~/.config`.
pub fn shortcuts_file() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or(PathBuf::from("~"));
            home.join(".config")
        });
    base.join("kglobalshortcutsrc")
}

/// The design's install location for the shipped binary (ADR-04 item 1).
pub fn installed_binary() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or(PathBuf::from("~"))
        .join(".local")
        .join("bin")
        .join("utter")
}

/// Run a Plan, capture output; spawn failure or non-zero exit is loud.
fn run(plan: Plan) -> (String, bool) {
    match plan.command().output() {
        Ok(out) => {
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr),
            );
            (text, out.status.success())
        }
        Err(e) => (format!("spawn failed: {}", e), false),
    }
}

/// Install-time registration contract (ADR-04 items 1–5): validate the
/// binary, folders before writes, write + presence-verify the whole
/// `.desktop` set, conflict-scan BOTH surfaces, bind via the config API,
/// apply live, and verify the read-back shows the key — never a silent
/// skip, never a silent clobber.
pub fn apply(bin: PathBuf) -> Result<Vec<String>, String> {
    let mut summary: Vec<String> = Vec::new();
    if !bin.is_absolute() {
        return Err(
            "binary must be an absolute, expanded path (ADR-04 install contract)".to_string()
        )
    }
    if !bin.exists() {
        return Err(format!("binary not present at install: {}", bin.display()))
    }

    let dir = desktop_dir();
    match std::fs::create_dir_all(&dir) {
        Ok(()) => (),
        Err(e) => return Err(format!("could not create {}: {}", dir.display(), e)),
    }

    // 1. `.desktop` files — write the set, then presence-verify the set.
    for c in CLIENTS {
        let bin_str = bin.display().to_string();
        let text = match c.desktop_text(&bin_str) {
            Ok(t) => t,
            Err(e) => return Err(format!("{}: {}", c.storage_id(), e)),
        };
        let file = dir.join(c.storage_id());
        match std::fs::write(&file, &text) {
            Ok(()) => (),
            Err(e) => return Err(format!("write {}: {}", file.display(), e)),
        }
        match std::fs::read_to_string(&file) {
            Ok(back) => {
                if back != text {
                    return Err(format!("{}: presence verify failed", c.storage_id()))
                }
            }
            Err(e) => return Err(format!("presence verify {}: {}", file.display(), e)),
        }
        summary.push(format!("wrote {}", file.display()))
    }

    // 2. Conflict scan, surface one: the literal file text.
    let claims_text = match std::fs::read_to_string(shortcuts_file()) {
        Ok(t) => t,
        Err(_) => "".to_string(),
    };
    for c in CLIENTS {
        let hits = c.conflicts_for(&claims_text);
        if !hits.is_empty() {
            let mut owners = "".to_string();
            for h in hits {
                if !owners.is_empty() {
                    owners = format!("{}, {}", owners, "")
                }
                owners = format!("{}{} / {}", owners, h.group, h.name)
            }
            return Err(format!(
                "key {} already claimed: {} — pick a free key or remove it first, never clobber",
                c.keyseq(),
                owners,
            ))
        }
    }

    // 3. Probe (advisory) + bind + live-apply + read-back, per client.
    for c in CLIENTS {
        let key = key_int(&c.keyseq())?;
        let (reply, ok) = run(c.probe_plan()?);
        if ok && probe_taken(&reply) == Some(true) {
            return Err(format!(
                "D-Bus probe: key {} is claimed live: {}",
                c.keyseq(),
                reply.trim(),
            ))
        }
        let (out, ok) = run(c.bind_plan());
        if !ok {
            return Err(format!("bind failed: {}", out.trim()))
        }
        let (out, ok) = run(c.apply_plan()?);
        if !ok {
            return Err(format!("live apply failed: {}", out.trim()))
        }
        let (reply, ok) = run(c.readback_plan());
        if !ok {
            return Err(format!("read-back failed: {}", reply.trim()))
        }
        if !parse_ints(&reply).contains(&key) {
            return Err(format!(
                "read-back does not show the key — bind not done: {}",
                reply.trim(),
            ))
        }
        summary.push(format!("bound {} -> {} (read-back {} confirmed)",
            c.storage_id(), c.keyseq(), reply.trim()))
    }

    Ok(summary)
}

/// Uninstall cleanup (research doc "Uninstall cleanup"): remove the
/// `.desktop` files, drop the `[services][<id>]` groups from
/// `kglobalshortcutsrc`, clear the bindings with an empty list, and verify
/// each clear read-back is empty.
pub fn uninstall() -> Result<Vec<String>, String> {
    let mut summary: Vec<String> = Vec::new();

    for c in CLIENTS {
        let file = desktop_dir().join(c.storage_id());
        match std::fs::remove_file(&file) {
            Ok(()) => summary.push(format!("removed {}", file.display())),
            Err(_) => summary.push(format!("{} absent (clean state)", file.display())),
        }
    }

    let own_headers: Vec<String> = CLIENTS.iter()
        .map(|c| c.header().to_string())
        .collect();
    let path = shortcuts_file();
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut keep: Vec<String> = Vec::new();
            let mut drop = false;
            for raw in text.lines() {
                let line = raw.trim();
                if own_headers.contains(&line.to_string()) {
                    drop = true
                } else if !line.is_empty() && line.starts_with("[") {
                    drop = false
                }
                if !drop {
                    keep.push(raw.to_string())
                }
            }
            let mut text_out = "".to_string();
            for s in keep {
                text_out = format!("{}{}\n", text_out, s)
            }
            match std::fs::write(&path, text_out) {
                Ok(()) => summary.push(format!("dropped our groups from {}", path.display())),
                Err(e) => return Err(format!("rewrite {}: {}", path.display(), e)),
            }
        }
        Err(_) => summary.push("no kglobalshortcutsrc to clean".to_string()),
    }

    for c in CLIENTS {
        let (out, ok) = run(c.clear_plan());
        if !ok {
            return Err(format!("clear failed for {}: {}", c.storage_id(), out.trim()))
        }
        let (reply, ok) = run(c.readback_plan());
        if !ok || !parse_ints(&reply).is_empty() {
            return Err(format!(
                "clear read-back still shows keys for {}: {}",
                c.storage_id(),
                reply.trim(),
            ))
        }
        summary.push(format!("cleared {}", c.storage_id()))
    }

    Ok(summary)
}
