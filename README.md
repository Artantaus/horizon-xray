# Horizon X-Ray

Selective client-side X-Ray for Horizon Minecraft Java Edition 26.3.

## Current native package

The first native-source package is available at **[`dist/horizon-xray-0.1.0.hmod`](dist/horizon-xray-0.1.0.hmod)**.

This is a source `.hmod` archive, not a precompiled DLL. It contains the complete Cargo project, Horizon manifest, Rust source, panel UI, language assets and implementation notes. The launcher compiles it against the exact-build SDK.

## Features in the package

- Ore whitelist by namespaced block ID and merged registry tag (including modded IDs/tags).
- Selected ores keep vanilla rendering.
- Eligible ordinary full-cube background blocks are re-emitted through the translucent section pass.
- Player-controlled background opacity from 10–90%, default 30%.
- Water, lava, registered fluid-bearing states, waterlogged states and block entities are protected.
- Complex, non-solid, non-cube, cutout, animated and already-translucent models remain vanilla-visible.
- Rebindable X-Ray toggle (default X) and ore-selection editor (default P).
- Options > Mods toggle and opacity slider.
- Persistent ore selection.

## Exact target

- Launcher: Horizon Launcher `0.2.109-mirror.3`
- Game: Minecraft 26.3, Nightly 2026-11-22 (`f1bb66f`)
- Horizon source: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
- Horizon Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
- SDK: `sdk-f1bb66f353cf67f2aa4665293fc75c8d91186fc7`

The older Nightly `6d765e0` is separate and remains untouched.

## Install and build

1. Select the instance using Nightly `f1bb66f`.
2. Add `dist/horizon-xray-0.1.0.hmod` to that instance's native mods (or use the launcher's mod import flow).
3. In Horizon Launcher, run **Build native mods** and allow native code when prompted.
4. Launch the world. X toggles X-Ray, P edits the ore whitelist, and Options > Mods contains the toggle and opacity slider.

## Verification status

The package archive, ZIP integrity, manifest TOML and Cargo manifest have been checked. A native compiler run has **not** been performed in this environment because Rust/Cargo and the target SDK are not installed here. The first launcher build and in-game verification are still required. In particular, verify translucent sorting/overdraw and performance in dense chunks and custom resource packs.

See [implementation notes](docs/NATIVE_PACKAGE.md), [target setup](docs/TARGET_NIGHTLY_F1BB66F.md), and [reference audit](docs/REFERENCE_BUNDLE_AUDIT.md).
