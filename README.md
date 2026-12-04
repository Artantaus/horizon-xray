# Horizon X-Ray

A selective, client-side X-Ray mod for Horizon (Minecraft Java Edition 26.3).

**Status: foundation core only — not yet a loadable `.hmod`.**

The current code isolates the filtering policy so it can be unit-tested independently from Horizon's renderer. The Horizon SDK adapter and version-pinned native rendering mixin are intentionally pending until the exact source/SDK commits can be inspected and compiled.

## Planned behavior

- Selected ores: normal opacity.
- Other ordinary blocks: player-adjustable reduced opacity.
- Water and lava: always normal opacity.
- Other fluids and block entities: protected by default.
- Modded ores: selectable by namespaced block ID or registry tag.
- Shortcut: configurable in Horizon's controls.

The initial opacity recommendation is 30% visible opacity, with a planned 10–90% slider. A non-zero minimum keeps background blocks visible.

## Core tests

When Rust is installed:

```sh
cargo test
```

## Next integration stage

Read `docs/IMPLEMENTATION.md` before adding any native mixin. Do not guess the target method or game pin; native mixins are tied to the exact Horizon build.
