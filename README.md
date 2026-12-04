# Horizon X-Ray

A selective, client-side X-Ray mod for Horizon (Minecraft Java Edition 26.3).

**Status: foundation core only — not yet a loadable `.hmod`.**

The current code isolates the filtering policy so it can be unit-tested independently from Horizon's renderer. The Horizon SDK adapter and version-pinned native rendering mixin are intentionally pending until the exact source/SDK surface is wired in and compiled.

## Planned behavior

- Selected ores: normal opacity.
- Other ordinary blocks: player-adjustable reduced opacity.
- Water and lava: always normal opacity.
- Other fluids and block entities: protected by default.
- Modded ores: selectable by namespaced block ID or registry tag.
- Shortcut: configurable in Horizon's Controls.

The initial opacity recommendation is 30% visible opacity, with a planned 10–90% slider. A non-zero minimum keeps background blocks visible.

## Target compatibility

- Game: Minecraft 26.3, Nightly `6d765e0`.
- Horizon source: `6d765e0ea3207d5dddeee87b0c64e09222767993`.
- Horizon Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- Modern `.hmod` builds require Horizon Launcher 0.2.70 or newer. Launcher 0.2.0 is too old for this package format; update the launcher but keep the installed Nightly instance.

See `docs/REFERENCE_BUNDLE_AUDIT.md` for the source audit and integration notes.

## Core tests

When Rust is installed:

```sh
cargo test
```

## Next integration stage

Implement the Horizon adapter, register settings and key mapping, inspect the exact target SDK's terrain mesh path, then route eligible background geometry through a true translucent pass. Do not guess a mixin target or assume that alpha in an opaque pass creates transparency.

The build must be checked with the launcher-native build against the exact pinned SDK and tested in game, especially water/lava, block entities, custom ores, chunk remeshing and toggle transitions.
