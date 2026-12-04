# Native package: 0.1.0

## Package contents

`dist/horizon-xray-0.1.0.hmod` is a modern Horizon native-source archive. It contains:

- `horizon-mod.toml`: mod identity, API, side and exact native pins.
- `Cargo.toml`: Rust crate with the SDK path dependency.
- `src/lib.rs`: Horizon hooks, ore registry filtering, persistent config, visibility classifier and translucent section renderer.
- `src/panel.rs`: ore ID/tag whitelist editor.
- `assets/horizon_xray/lang/en_us.json`: Options and key labels.
- `docs/IMPLEMENTATION.md`: architecture and test plan.

## Safety classification

The mod uses Horizon state metadata to exclude block entities and registered fluid-bearing states. It also checks water/lava identities and waterlogged/fluidlogged properties. Only full-cube, solid-render models with non-cutout, non-animated and non-translucent faces enter the fade path. Other models remain vanilla-visible.

## Validation completed here

- ZIP archive integrity check passed.
- First entry is `horizon-mod.toml`.
- Manifest TOML parsed successfully.
- Cargo manifest TOML parsed successfully.
- Exact pins match the selected Nightly `f1bb66f` and Mixins `e59da909`.

## Validation not completed

No Rust/Cargo compiler or target Horizon SDK was installed in this execution environment. Therefore no native compile, launcher package check or in-game render test is claimed.

## First test on the player's launcher

After importing the package into the `f1bb66f` instance, choose **Build native mods** in Horizon Launcher. If the build fails, share the complete build log. After a successful build, verify:

1. X toggles the effect and can be rebound.
2. P opens the ore editor; exact block IDs and registry tags save and reload.
3. Selected ores remain opaque and unselected ordinary full-cube blocks use the opacity slider.
4. Water, flowing water, lava, flowing lava, waterlogged blocks and block entities remain visible.
5. Chunk remeshing works after changing the settings and after resource reload.
6. Performance/translucent sorting remains acceptable in dense caves.

The package is a first implementation candidate, not yet a confirmed in-game release.
