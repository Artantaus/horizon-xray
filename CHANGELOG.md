# Changelog

## 0.1.0 — first Horizon native-source package

- Add `dist/horizon-xray-0.1.0.hmod`, pinned to Nightly `f1bb66f`.
- Add ore selection by namespaced block ID or merged registry tag.
- Add player-controlled 10–90% background opacity (default 30%).
- Add rebindable X-Ray toggle and ore-selection editor.
- Re-emit eligible background cube faces through the translucent section pass.
- Protect water, lava, fluid-bearing states, waterlogged states and block entities.
- Leave complex, cutout, animated and already-translucent models vanilla-visible.

## 0.1.1 — target Nightly update

- Selected Nightly 2026-11-22 `f1bb66f` as the development target.
- Pinned the full Horizon source and Horizon Mixins revisions.
- Kept the existing Nightly `6d765e0` as a separate, untouched target.

## 0.1.0-foundation

- Added the engine-independent filtering policy prototype and its unit tests.
