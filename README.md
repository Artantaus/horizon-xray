# Horizon X-Ray

A selective, client-side X-Ray mod for Horizon Minecraft Java Edition 26.3.

## Current package

A first native-source `.hmod` package has been generated for the exact development target. It is provided separately in the current ChatGPT conversation as `xray.hmod`; it is not a precompiled native library. Horizon Launcher compiles the source package against the selected instance's exact SDK.

The binary is deliberately not committed under `dist/` until a launcher-side native build and in-game test confirm it. See `docs/NATIVE_PACKAGE.md` for the artifact checksum and validation status.

## Features in the package

- Ore whitelist by namespaced block ID and merged registry tag, including modded IDs/tags.
- Selected ores retain vanilla rendering.
- Eligible ordinary full-cube background blocks are re-emitted through the translucent section pass.
- Player-controlled background opacity from 10–90%, default 30%.
- Water, lava, registered fluid-bearing states, waterlogged states and block entities are protected.
- Complex, non-solid, non-cube, cutout, animated and already-translucent models remain vanilla-visible.
- Rebindable X-Ray toggle (default X) and ore-selection editor (default P).
- Options > Mods master toggle and opacity slider.
- Persistent ore selection.

## Exact target

- Launcher: Horizon Launcher `0.2.109-mirror.3`
- Game: Minecraft 26.3, Nightly 2026-11-22 (`f1bb66f`)
- Horizon source: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
- Horizon Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
- SDK: `sdk-f1bb66f353cf67f2aa4665293fc75c8d91186fc7`

The earlier Nightly `6d765e0` remains a separate, untouched install.

## Install and build

1. Select the instance using Nightly `f1bb66f`.
2. Import `xray.hmod` into that instance's native-mods area or use the launcher's native mod import flow.
3. In Horizon Launcher, run **Build native mods** and allow native code when prompted.
4. Launch the game. X toggles X-Ray, P opens the ore editor, and Options > Mods contains the toggle and opacity slider.

## Verification status

The local archive passed ZIP integrity and manifest/Cargo TOML parsing. A native compiler run has **not** been performed in this environment because Rust/Cargo and the target SDK are unavailable here. The first launcher build and in-game verification are still required, especially translucent sorting/overdraw, fluid protection, custom resources and performance.

The source architecture and limitations are documented in [Native package notes](docs/NATIVE_PACKAGE.md), [target setup](docs/TARGET_NIGHTLY_F1BB66F.md), and [reference audit](docs/REFERENCE_BUNDLE_AUDIT.md).
