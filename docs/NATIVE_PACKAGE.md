# Native package: 0.1.0

## Generated artifact

- Filename: `xray.hmod`
- Format: modern Horizon native-source ZIP archive (not a precompiled DLL)
- Size: 11,265 bytes
- SHA-256: `f40216d07d47d0322c65600386394cdacd03fb4c158387d3620f94f342ab6951`
- Target launcher: Horizon `0.2.109-mirror.3`
- Game: Minecraft 26.3 Nightly 2026-11-22 (`f1bb66f`)
- Horizon: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
- Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

## Package contents

- `horizon-mod.toml`: mod identity, API, side and exact native pins.
- `Cargo.toml`: Rust crate with the SDK path dependency.
- `src/lib.rs`: Horizon hooks, ore registry filtering, persistent config, visibility classifier and translucent section renderer.
- `src/panel.rs`: ore ID/tag whitelist editor.
- `assets/horizon_xray/lang/en_us.json`: Options and key labels.
- `LICENSE`.

## Safety classification

The mod uses Horizon state metadata to exclude block entities and registered fluid-bearing states. It also checks water/lava identities and waterlogged/fluidlogged properties. Only full-cube, solid-render models with non-cutout, non-animated and non-translucent faces enter the fade path. Other models remain vanilla-visible.

## Validation completed here

- ZIP archive integrity check passed.
- First entry is `horizon-mod.toml`.
- Manifest TOML parsed successfully.
- Cargo manifest TOML parsed successfully.
- Exact Horizon/Mixins pins match Nightly `f1bb66f`.
- Vanilla sprite names are qualified with the `minecraft:` namespace before submission to the section geometry renderer.

## Validation not completed

No Rust/Cargo compiler or target Horizon SDK was installed in this execution environment. Therefore no native compile, launcher package check or in-game render test is claimed.

## First test on the player's launcher

After importing the package into the `f1bb66f` instance, choose **Build native mods** in Horizon Launcher. If the build fails, share the complete build log.

After a successful build, verify:

1. X toggles the effect and can be rebound.
2. P opens the ore editor; exact block IDs and registry tags save and reload.
3. Selected ores remain opaque and unselected eligible full-cube blocks use the opacity slider.
4. Water, flowing water, lava, flowing lava, waterlogged blocks and block entities remain visible.
5. Chunk remeshing works after changing settings and after resource reload.
6. Performance/translucent sorting remains acceptable in dense caves.

The package is a first implementation candidate, not yet a confirmed in-game release.
