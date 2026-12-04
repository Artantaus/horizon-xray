# Audit of the supplied Horizon example bundles and X-Ray routes

This document records what was directly inspected and what remains a design hypothesis. No renderer implementation is claimed complete.

## 1. Legacy examples: minimap and zoom

Inputs inspected:

- `minimap.hnmod`
- `zoom.hnmod`

Both are ZIP bundles using the legacy native-mixin layout.

### Shared metadata

Both `horizon-native.json` files declare:

- game: `26.3`
- hooks: `1`
- Horizon revision: `6f8c7a0e5d531d3834c4d0be4659a1db8e7e5c2a`
- Horizon Mixins revision: `0d6b103c70633d8fd9443d8d0acd3aadaacedb06`
- schema: `1`

These pins are not the target build for this project.

### Patterns demonstrated

**Minimap**
- Registers a Mods-screen entry through `native_mods`.
- Exposes settings through `native_settings`.
- Persists setting changes with `native_settings_click`, `native_setting` and `native_set_setting`.
- Uses `native_minimap` to contribute a `NativeMinimap` value.

**Zoom**
- Registers a configurable key through `native_key`.
- Handles wheel input through `native_wheel`.
- Uses `native_zoom` to contribute a `NativeZoom` value.

These are useful historical references for controls and UI, but they are not the package format we should target for a current `.hmod`.

## 2. Modern example: Gamma 1.0.2

Input inspected: `gamma-1.0.2.hmod`.

This is a modern native-source `.hmod` archive. It contains:
- `horizon-mod.toml`
- `Cargo.toml` and `Cargo.lock`
- `src/lib.rs`
- `src/mixins/tick_gamma.rs`
- namespaced language assets

The manifest pins:
- game: `26.3`
- Horizon: `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`
- Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

That Horizon pin is the 20 November build, not this project's 18 November Nightly. Gamma is therefore a source/API reference, not a drop-in package for the project's target.

### Patterns we can reuse

- A modern native mod has a root `horizon-mod.toml` and a Cargo crate.
- The Cargo dependency points to the build-specific local SDK under `.horizon/sdk/api/crates/horizon-mod-api`.
- `#[mod_api::horizon_mod]` implements `mod_api::Hooks`.
- `Registrar::register_key_mapping` exposes a rebindable key in Controls.
- `Registrar::register_setting` exposes a setting in Options > Mods.
- A `[[native.bridge]]` declaration exposes selected game fields to a native mixin helper.
- A `[[native.mixin]]` entry patches an exact function using a typed helper and bindings.
- Gamma changes only the renderer's gamma field; it does not demonstrate block meshing or translucency.

We can use this structure for X-Ray's UI, shortcut, persistent setting and main mod entry. We must replace Gamma's build pins with the exact target pins below before building.

## 3. Exact target pin discovered for Nightly 6d765e0

A public native-mod project records its compatibility metadata at the commit that migrated to the same Nightly:

- Reference commit: [DraimHorizon 7a6f3746](https://github.com/DraimCiDo/DraimHorizon/commit/7a6f3746d683697ad7e34f6ebe57f11b165815e4)
- `compatibility.json` at that commit records:
  - Horizon repository: `horizon-rust/horizon`
  - Horizon revision: `6d765e0ea3207d5dddeee87b0c64e09222767993`
  - Horizon Mixins repository: `horizon-rust/horizon-mixins`
  - Mixins revision: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
  - game: `26.3`
  - channel: `nightly`

This is the exact full source pin for the requested Nightly, not a guess from its seven-character display name.

That same reference project's Horizon platform notes describe the modern flat `.hmod` route: the package contains `horizon-mod.toml`, a Cargo project, Rust sources and assets. The launcher builds the native mod against the prebuilt, exact-build Mod SDK; it does not need to rebuild the whole game source.

## 4. X-Ray rendering reference: Sunset

A separate Horizon project, Sunset, contains an X-Ray mesher implementation. Its inspected code:
- sets a list of block-state IDs which should remain visible;
- filters other block states as air while a chunk section is being meshed;
- rebuilds affected sections when the selected block list or toggle changes;
- preserves water/lava according to its own configuration.

This demonstrates that a native mesher hook is a real path for X-Ray behavior. However, the inspected implementation is a **hide/show** X-Ray, not the reduced-opacity behavior requested here. Its code is from a different Horizon branch/build and must not be copied into this project as if it were compatible with Nightly `6d765e0`.

The relevant files in that reference are:
- `client/mixins/sunset/xray.rs`
- `client/mixins/sunset/xray_flags.rs`
- `client/mixins/sunset/xray_get.rs`
- `client/mixins/sunset/xray_unpack.rs`
- `client/sunset/src/xray.rs`

## 5. Chosen direction for Horizon X-Ray

Use Gamma's modern `.hmod` source structure for:
- the Options > Mods controls;
- the ore selection settings;
- the player-adjustable opacity setting;
- the rebindable shortcut;
- persistence and toggle state.

Use a target-pinned native rendering mixin for the terrain path.

The desired rendering behavior remains:
- selected ores render normally;
- ordinary non-selected background blocks render with user-configured, non-zero reduced opacity;
- water, lava and other fluid geometry remain unchanged;
- block entities remain unchanged;
- disabling X-Ray restores normal rendering;
- a setting change invalidates/rebuilds affected chunk sections.

### Important transparency constraint

Do not assume that writing a lower alpha into an ordinary opaque material makes it translucent. Horizon's shader material/alpha documentation distinguishes coverage from alpha blending: a solid/opaque pass may use alpha for coverage rather than blending. A viable implementation must put eligible block geometry through a translucent rendering path (or provide an equivalent renderer-level composition), then apply the configured opacity there.

A shader-only material edit is not yet proven to meet the requirement. The exact target's mesh output, layer assignment and fluid handling must be inspected before choosing the final patch. If a per-block mesh-stage classification is not available, we will evaluate a screen-space multi-layer composition as a separate prototype; it must preserve water/lava and must be performance-tested.

## 6. Launcher version confirmed from the user's About screenshot

The screenshot shows:

- Launcher: `0.2.0`
- Game: `nightly-2026-11-18-6d765e0`

Official Horizon documentation says launchers from `0.2.70` onward refuse the old `.hnmod` format and use the modern `.hmod` format. Launcher `0.2.70` release notes list the Horizon Mod API as a new feature. Therefore, launcher `0.2.0` is below the required minimum for this project's modern `.hmod` output.

The supplied files explain the difference:
- `minimap.hnmod` and `zoom.hnmod`: legacy native-mixin packages, suitable for the old launcher line.
- `gamma-1.0.2.hmod`: modern native Mod API package, requiring a launcher with modern `.hmod` support.

Gamma's manifest pins Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` (Nightly 2026-11-20), not the target `6d765e0`. Do not install it as if it were built for this project's target.

**Required action before installing the X-Ray package:** update to Horizon Launcher `0.2.70` or newer. This does not mean changing the Minecraft target: keep the installed Nightly `6d765e0` instance if the updated launcher still lists it, or reinstall that exact Nightly if needed. Do not delete the launcher's data folder when updating.

## 7. Build and install route

For a modern native `.hmod`:
- the package is placed in the selected instance's `horizon-native-mods/` directory (or installed from the launcher's Mods page);
- the launcher builds it against the instance's pinned SDK;
- the native build command is `horizon-launcher native-build <project> --instance <instance> --trust-native-code`.

A modern launcher can fetch its SDK and native build toolchain when needed. Installing a finished `.hmod` does not require the player to manually clone the Horizon game source. A mod developer can additionally use `cargo horizon-mod check` and `cargo horizon-mod build`.

Native mods run with the player's rights. Only install a source bundle whose contents you trust.

## 8. Remaining implementation work

- Update launcher from `0.2.0` to at least `0.2.70`; verify it reports the new version in About.
- Keep the Minecraft game target on Nightly `6d765e0`.
- Create the `.hmod` project pinned to Horizon `6d765e0ea3207d5dddeee87b0c64e09222767993` and Mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- Inspect the target SDK's renderer/mesher surface and identify a stable injection point.
- Implement block classification and a true translucent path with configurable alpha.
- Keep water, lava and block entities out of the alpha override.
- Add tests for config, ore selection and protection rules.
- Run the launcher-native build and test in the target instance. Do not label a source archive as a working X-Ray until those steps pass.
