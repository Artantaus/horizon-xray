# Audit of the supplied Horizon example bundles

Inspected inputs:

- `minimap.hnmod`
- `zoom.hnmod`

Both archives are ZIP bundles using the legacy native-mixin layout.

## Shared metadata

Both `horizon-native.json` files declare:

- game: `26.3`
- hooks: `1`
- tested Horizon revision: `6f8c7a0e5d531d3834c4d0be4659a1db8e7e5c2a`
- Horizon Mixins revision: `0d6b103c70633d8fd9443d8d0acd3aadaacedb06`
- schema: `1`

This differs from the target Nightly named by the project owner: `nightly-2026-11-18-6d765e0`. Hook-only bundles may be compatible with later builds when their required hook API is present, but a new injection into renderer internals must be pinned and checked against the exact target source.

## Patterns demonstrated

### Minimap

- Adds a row to the Mods screen through `native_mods`.
- Exposes configuration labels through `native_settings`.
- Persists button changes through `native_settings_click`, `native_setting` and `native_set_setting`.
- Uses the `native_minimap` hook to contribute a `NativeMinimap` value.
- Keeps pure settings logic in a module under `mixins/minimap/runtime.rs`.

### Zoom

- Uses `native_key` for a configurable key binding.
- Uses `native_wheel` for scroll input.
- Uses `native_zoom` to contribute a `NativeZoom` value.
- Reuses the same Mods list/settings/settings-click pattern.
- Keeps zoom state and pure settings logic in `mixins/zoom/runtime.rs`.

These are useful references for settings, key bindings, state, and stable native hook injections.

## Important limitation for X-Ray opacity

Neither supplied archive changes terrain chunk meshes or per-block opacity. The public visibility Part is boolean (draw the block or hide it); it is not a partial-alpha control and also affects fluid/block-entity visibility. It cannot satisfy this project's protected-fluid and reduced-opacity requirements by itself.

Two renderer routes need investigation against the exact target build:

1. A chunk-meshing/native mixin that changes eligible solid block geometry/material to a translucent path while leaving fluids and block entities untouched.
2. Horizon's shader material route: the shader API supports material entries mapped to blocks/sprites and a translucent flag, while a material shader can choose alpha. This could be a cleaner opacity implementation, but the mapping and dynamic modded-ore selection behavior must be validated. A shader pack alone does not provide the required shortcut key; a native bridge may be necessary.

Do not claim either route is complete until it is built and tested on Nightly `6d765e0`.

## Package-format caution

The supplied files are `.hnmod`, not `.hmod`. Current Horizon documentation describes the modern `.hmod` native-source package separately and says launchers from 0.2.70 onward do not load old `.hnmod` bundles. The owner previously reported launcher 0.2.0, so the exact installed launcher build/format support needs to remain explicit before choosing which output extension to target.

Modern native `.hmod` packages use a root `horizon-mod.toml`, Cargo project and Rust sources. Legacy `.hnmod` packages use `horizon-native.json`, `horizon-mixin.toml` and helper/module source under `mixins/<id>/`.

## Next required verification

- Confirm exact launcher build string (not only the major/minor shorthand).
- Resolve the full Horizon source commit behind Nightly `6d765e0`.
- Resolve the matching Horizon Mixins revision or SDK pin for that build.
- Inspect the target's render pipeline and available shader API/version before choosing a renderer route.
- Build and test on the target instance; do not ship a placeholder package as a working X-Ray mod.
