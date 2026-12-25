# VectorStrike — Project Overview

VectorStrike is the native Rust vector illustration studio in the PWDS Strike Suite (`Gerbzz/VectorStrike`).

## Architecture

VectorStrike is organized as a Cargo workspace (`edition = "2024"`, MSRV `1.100`, pinned via `Cargo.lock`):

- **Desktop application (`apps/vectorcraft`, binary `vectorstrike`):** Native `egui` + `wgpu` desktop studio with embedded Windows PE icon and `VERSIONINFO` (`apps/vectorcraft/build.rs`), isolated user settings/recovery/logs, GPU adapter selection, tablet/stylus input, and optional authenticated localhost control channel.
- **Headless CLI & MCP (`apps/vectorcraft-cli`, binary `vectorcraft-cli`):** Scriptable batch execution, format conversion, thumbnail generation, benchmarking, and stdio MCP automation server.
- **Core engine & document stack (`crates/*`):**
  - `vectorcraft-doc` — vector scene graph, artboards, layers, paths, symbols, swatches, styles, and typography model.
  - `vectorcraft-format` — native `.vstrike` (`"format": "vstrike"`) envelope with read compatibility for `.vectorcraft` and `.drawcraft`.
  - `vectorcraft-engine` — session state, undo/redo command history, file I/O, color management, scripting, and sandboxed WebAssembly plug-ins.
  - `vectorcraft-render` / `vectorcraft-text` / `vectorcraft-svg` / `vectorcraft-pdf` / `vectorcraft-eps` / `vectorcraft-cad` / `vectorcraft-affinity` — pure-Rust rendering (`vello_cpu`), HarfBuzz/Skrifa text shaping, and vector/CAD/document interoperability.
  - `vectorcraft-ui-egui` — thin `egui` UI shell (window chrome, menus, tools, panels, dialogs, brand mark).

## Upstream Baseline

- **Upstream repository:** `storytold/vectorcraft`
- **Pinned upstream commit:** `2d91fa004e75ab2342b2fa578062c47ccb217eeb` (`v0.27.0` release line / workspace Cargo version `0.25.3`, +43,168 upstream commits ahead of archived prior checkpoint `231a97dd51a8dc39f62449ee81bc490f7ba9fe5c`).
- **Workspace crates:** Internal `vectorcraft-*` crate names are preserved to keep upstream diffs clean and maintainable; the shipped desktop binary target is `vectorstrike` (`vectorstrike.exe` on Windows).

## Strike Branding & Customizations

- **Approved branding & PE metadata:** Approved praying-mantis VectorStrike artwork (`assets/branding/VectorStrike.{png,ico}`, `assets/branding/VectorStrike-128.rgba`, `docs/branding/VectorStrike.webp`) and PWDS marks are embedded into the Windows executable resource (`apps/vectorcraft/build.rs`) and runtime UI mark (`crates/ui-egui/src/brand.rs`). Upstream ArtCraft brand marks (`docs/brand/`), donor app icons (`assets/app-icon/`), and upstream `storytold/*` CI/signing workflows are removed.
- **Native `.vstrike` continuity:** `.vstrike` is registered as the default native save format while preserving compatibility for opening `.vectorcraft`, `.drawcraft`, SVG, PDF, AI, EPS, Affinity, CDR/CMX, DXF/DWG, PSD, and `.pcraft` files.
- **Profile & credential isolation:** User preferences, logs, recovery copies, libraries, and caches live in `%APPDATA%\VectorStrike` on Windows (`~/Library/Application Support/VectorStrike` on macOS, `~/.config/vectorstrike` on Linux), or portable `VectorStrikeData` beside `vectorstrike.exe` when `portable.txt` / `VectorStrike.portable` is present. OS window identity is `org.strike.vectorstrike` and plugin-grant keyring service is `org.strike.vectorstrike.plugin-grants`.
- **Disabled upstream updater & cloud sign-in:** Upstream ArtCraft auto-update checks (`updates_ui.rs` / `disable_updates()`) and ArtCraft cloud account sign-in are disabled so VectorStrike never prompts users to overwrite builds with upstream releases or sign in to upstream services. Help and About links point to PWDS and `Gerbzz/VectorStrike`.
- **Launcher integration:** Root `strike-app.json` declares the canonical PWDS Strike Launcher contract (`id: "vectorstrike"`, `repo: "Gerbzz/VectorStrike"`, `binary_name: "vectorstrike.exe"`, `appdata_dir: "%APPDATA%\\VectorStrike"`).

## Build & Verification

```powershell
# Verify Cargo workspace graph and lockfile without compiling
cargo metadata --locked --no-deps --format-version 1

# Format check
cargo fmt --check

# Acceptance workflow test (native .vstrike round-trip + SVG export)
cargo test --locked -p vectorcraft-engine --test vectorstrike_workflow

# Release build (Windows x64 with embedded VectorStrike icon & VERSIONINFO)
$env:VECTORSTRIKE_REQUIRE_WINRES = "1"
cargo build --locked --release -p vectorcraft --bin vectorstrike
cargo build --locked --release -p vectorcraft-cli --bin vectorcraft-cli
```

## Windows Release Workflow

`.github/workflows/release-windows.yml` runs on `windows-latest` on `workflow_dispatch` and `v*` tags:

1. Validates workspace metadata (`cargo metadata --locked --no-deps`) and `strike-app.json`.
2. Builds `vectorstrike.exe` (`-p vectorcraft --bin vectorstrike`) and `vectorcraft-cli.exe` (`-p vectorcraft-cli --bin vectorcraft-cli`) with `VECTORSTRIKE_REQUIRE_WINRES=1`.
3. Stages a portable bundle containing `vectorstrike.exe`, `vectorcraft-cli.exe`, `portable.txt`, `strike-app.json`, `build-manifest.json` (with SHA-256 checksums, version, commit, and binary names), and required license/attribution files (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`, `ASSETS.md`, `licenses/`).
4. Packages `VectorStrike-windows-x64.zip`, `vectorstrike-<version>-windows-x64-portable.zip`, `build-manifest.json`, and `SHA256SUMS.txt`, uploads them as a workflow artifact, and publishes a GitHub Release on `v*` tags.

## Provenance & Licensing

Original upstream VectorCraft code is licensed under `MIT OR Apache-2.0` (see `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`, `ASSETS.md`, and `licenses/`). First-party VectorStrike modifications omit package-level license fields in their modified manifests (`apps/vectorcraft`, `crates/engine`, `crates/format`, `crates/ui-egui`); see `SOURCE_SCOPE.md` and `STRIKE_PROVENANCE.md` for details.
