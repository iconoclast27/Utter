//! Trace beats — terse life signs, not logs (life-signs law).
//!
//! One beat per lifecycle boundary: `load` at boot, `call` around each
//! subprocess leg, `unload` at exit before anything is orphaned. Kept to a
//! single terse stderr line each; never flooding.

use std::io::Write;

/// A single terse trace beat.
pub struct Beat<'a> {
    pub phase: &'a str,
    pub leg: &'a str,
    pub detail: &'a str,
}

impl<'a> Beat<'a> {
    pub fn new(phase: &'a str, leg: &'a str, detail: &'a str) -> Self {
        Beat { phase, leg, detail }
    }
}

/// Emit a trace beat to stderr (terse, one line).
pub fn emit(beat: &Beat) {
    let line = format!("utter::{}::{}::{}", beat.phase, beat.leg, beat.detail);
    // Trace is best-effort: never let a write failure take down the app.
    let _ = writeln!(std::io::stderr(), "{}", line);
}

/// Load beat — emitted once at startup.
pub fn load() {
    emit(&Beat::new("load", "startup", "boot"));
}

/// Unload beat — emitted once at exit.
pub fn unload() {
    emit(&Beat::new("unload", "shutdown", "clean"));
}

/// Call-leg beat — emitted around each external/subprocess leg.
pub fn call(leg: &str, detail: &str) {
    emit(&Beat::new("call", leg, detail));
}
