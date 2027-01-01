# ADR-02: Utter release ritual (cargo-shaped)

Dan's ruling (2027-01-01): version authority **A** — `Cargo.toml` `[package] version`; declared assets — **none, yet** ("options make no sense, because there's no provision for obtaining the floor assets yet"); release tier — **EVERYTHING uses the test-release tier until I decide it's ready.**

## Version authority

`Cargo.toml` `[package] version` is Utter's single version authority — cargo is the arbiter for this crate (machine line: cargo-shaped, per the docket's 2026-12-31 correction). A bump edits this file and nothing else; the tag mirrors it. Plugin specifics (`manifest.json`, `main.js`, `versions.json`, `styles.css`) do not apply: Utter is not a plugin and never inherits them.

## Declared assets — undefined, gated

Utter declares **no release asset set** until a floor-asset provisioning leg exists and is ruled. No asset may be declared, attached, or verified until that ruling lands. Recorded as docket row **U-14**.

## Release tier

The test-release tier (`X.Y.Z-test.N`) applies to EVERY Utter release until Dan rules the shape ready. Promotion/CHANGELOG/stable is the only step gated by smoke PASSING on that test release; smoke is a consumer, never a predecessor of a build, bump, tag, or release.

## Spine (rides central AGENTS.md)

bump (`Cargo.toml`) → build → inspect (`git diff --stat`) → commit → push → tag + GitHub release → verify (`git ls-remote` shas at the named repo; asset digest vs local `sha256sum`; local tag owed separately). Tags immutable; never force-pushed; never release from a dirty tree. Machine line leads: `cargo build` exit 0 + `cargo test` GREEN + committed/pushed tree.
