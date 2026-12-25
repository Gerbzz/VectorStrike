# VectorStrike Source Scope

## Upstream Base
- **Upstream repository:** `https://github.com/storytold/vectorcraft`
- **Pinned commit SHA:** `2d91fa004e75ab2342b2fa578062c47ccb217eeb` (`v0.27.0` tag line / workspace `Cargo.toml` version `0.25.3`)
- **Prior archived base:** `231a97dd51a8dc39f62449ee81bc490f7ba9fe5c` (archived on tag `archive/pre-20261225`; **+43,168 commits** pulled)
- **Minimum Rust version:** `1.100` (declared in root `Cargo.toml`)

## Hygiene & Trademark Firewall
- Removed all upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, `.coderabbit.yaml`, and `sonar-project.properties`.
- Removed all upstream ArtCraft brand marks (`docs/brand/`) and donor dragon app icons (`assets/app-icon/`).
- Restored `.gitattributes` with `* -text` for line-ending safety on Windows.
- Disabled upstream ArtCraft self-update checks and installers (`VectorcraftApp::disable_updates()`, `updates_ui.rs`, `apps/vectorcraft/src/main.rs`, `apps/vectorcraft/src/app.rs`).

## First-Party VectorStrike Modifications
The following packages carry first-party VectorStrike changes and omit `license.workspace = true` (their unmodified upstream portions retain their original MIT OR Apache-2.0 grants; see `NOTICE` and `ATTRIBUTION.md`):
- `apps/vectorcraft/Cargo.toml` — `vectorstrike` desktop binary target, `build.rs` embedding `assets/branding/VectorStrike.ico` and VectorStrike Windows `VERSIONINFO`, `%APPDATA%\VectorStrike` / `VectorStrikeData` profile isolation, and disabled auto-update hooks.
- `crates/ui-egui/Cargo.toml` — `brand.rs` embedding approved `assets/branding/VectorStrike-128.rgba`, `chrome.rs` title bar without ArtCraft mark, `os_window.rs` (`org.strike.vectorstrike` / `VectorStrike`), `credits.rs` About info, and `updates_ui.rs` `disable_updates()`.
- `crates/format/Cargo.toml` — `.vstrike` (`STRIKE_EXTENSION`) native envelope write/sniff/read continuity alongside `.vectorcraft` and `.drawcraft`.
- `crates/engine/Cargo.toml` — `.vstrike` default native format registration in `fileio/formats.rs` & `fileio/native.rs`, plus `tests/vectorstrike_workflow.rs`.
