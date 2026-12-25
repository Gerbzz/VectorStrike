<p align="center">
  <img src="docs/branding/VectorStrike.webp" alt="Approved VectorStrike praying mantis logo" width="160" height="160">
</p>

<h1 align="center">VectorStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="PWDS company logo" width="120">
  </picture></a>
</p>

<p align="center"><strong>Make every line count.</strong></p>

<p align="center">A native desktop workspace for drawing and revising vector artwork. Build with paths, shapes, type, and layers; save an editable <code>.vstrike</code> document; and export SVG, PDF, EPS, DXF/DWG, and raster formats.</p>

<p align="center"><a href="#inside-the-workspace">Workspace</a> · <a href="#current-status">Current status</a> · <a href="#build-and-verification">Build</a> · <a href="#source-terms-and-attribution">Credits and source terms</a></p>

## Rust direction and modernization status

- **Target:** A Rust-native vector illustration studio, adapting the upstream `storytold/vectorcraft` workspace with VectorStrike first-party branding, `.vstrike` document continuity, isolated `%APPDATA%\VectorStrike` user settings, and disabled upstream auto-update feeds.
- **Current implementation:** The [Cargo workspace](Cargo.toml) and [desktop entry point](apps/vectorcraft/src/main.rs) (`vectorstrike` binary) are pure Rust (`egui` + `wgpu`), upgraded onto `storytold/vectorcraft` commit `2d91fa004e75ab2342b2fa578062c47ccb217eeb` (`v0.27.0` tag / `0.25.3` workspace Cargo version, +43,168 commits ahead of the prior `231a97dd51a8` checkpoint).
- **Approved branding integrated:** Both the Windows executable resource (`apps/vectorcraft/build.rs` -> `assets/branding/VectorStrike.ico`) and the native window / title-bar / About mark (`crates/ui-egui/src/brand.rs` -> `assets/branding/VectorStrike-128.rgba`) embed the approved praying-mantis VectorStrike artwork. Upstream ArtCraft brand marks (`docs/brand/`, `assets/app-icon/`) and upstream CI/updater hooks are removed or disabled.

![VectorStrike desktop editor with the original Tidal Forms vector poster open](assets/screenshots/vectorstrike-workspace.png)

*Earlier Windows source checkpoint capture at 1440 × 900 showing original sample artwork ("Tidal Forms"). Fresh post-upgrade screenshots should be recaptured once a signed/WDAC-approved local Windows build runs.*

## Inside the workspace

### Draw a composition from editable parts

Build compositions from rectangles, ellipses, paths, symbols, intertwine groups, type, and layers. Save natively as `.vstrike` while retaining compatibility for opening `.vectorcraft`, `.drawcraft`, SVG, PDF, AI, EPS, Affinity, CDR/CMX, DXF/DWG, PSD, and `.pcraft` files.

### Recolor one shape

![VectorStrike showing the center ellipse selected and recolored mint in the Properties panel](assets/screenshots/vectorstrike-recolor.png)

### See the document structure

![VectorStrike narrow window with its Layers panel showing the poster's separate vector objects](assets/screenshots/vectorstrike-layers.png)

## Current status

VectorStrike is upgraded on branch `upgrade/craft-20261225` onto `storytold/vectorcraft@2d91fa004e75ab2342b2fa578062c47ccb217eeb`. Legacy donor packaging scripts under `packaging/` remain unavailable for VectorStrike distribution until updated with VectorStrike bundle metadata.

## Build and verification

The root `Cargo.lock` pins the dependency graph. The root manifest declares **Rust 1.100** as its minimum (`rust-toolchain.toml` tracks `stable`). Leave `CRAFT_FONTS_DIR` unset for a build using only files in this repository.

```powershell
cargo metadata --locked --no-deps --format-version 1
$env:VECTORSTRIKE_REQUIRE_WINRES = "1"
cargo check --locked -p vectorcraft --bin vectorstrike
cargo test --locked -p vectorcraft-engine --test vectorstrike_workflow
cargo build --locked --release -p vectorcraft --bin vectorstrike
```

## Source terms and attribution

Original upstream VectorCraft code is provided under its MIT OR Apache-2.0 terms. Keep [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE), [`NOTICE`](NOTICE), [`ATTRIBUTION.md`](ATTRIBUTION.md), and [`ASSETS.md`](ASSETS.md) with that code. New VectorStrike first-party modifications omit a package-level license field in their modified manifests (`apps/vectorcraft`, `crates/engine`, `crates/format`, `crates/ui-egui`); see [`SOURCE_SCOPE.md`](SOURCE_SCOPE.md) and [`STRIKE_PROVENANCE.md`](STRIKE_PROVENANCE.md). Upstream ArtCraft trademarks and donor dragon app icons are omitted from this checkout.

## Source checkpoint

VectorStrike adapts the [VectorCraft](https://github.com/storytold/vectorcraft) workspace at `2d91fa004e75ab2342b2fa578062c47ccb217eeb` (`v0.27.0` release line / Cargo `0.25.3`, +43,168 commits ahead of prior base `231a97dd51a8dc39f62449ee81bc490f7ba9fe5c`). The desktop binary target is `vectorstrike`; internal `vectorcraft-*` crate names remain.

## PWDS brand artwork

The company mark in this masthead is the existing [official PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png), with the [official orange display asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg) for dark backgrounds.
