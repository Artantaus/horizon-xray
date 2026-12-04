# Horizon integration plan

This repository currently contains the engine-independent X-Ray policy core only.
It is intentionally **not** presented as a loadable Horizon `.hmod` yet.

## Confirmed product requirements

- Minecraft Java Edition through Horizon Rust Edition 26.3.
- Target game build: `nightly-2026-11-18-6d765e0`.
- Selective X-Ray: chosen ore blocks stay at normal opacity; other ordinary blocks are faded.
- The player controls background-block opacity. The initial recommendation is 30% visible opacity, adjustable from 10% to 90% (never 0%).
- Water and lava always keep vanilla visibility. The implementation also protects other fluids and block entities by default.
- A configurable key mapping toggles X-Ray.
- Ore selection supports exact namespaced block IDs and registry tags for modded content.
- Client-side only; it must not change world blocks or send X-Ray state to a server.

## Planned module boundaries

- `config`: runtime settings and ore selections.
- `render_policy`: pure decision logic, independent of Horizon internals.
- `horizon_adapter` (not implemented): register the settings and key mapping with `mod_api`.
- `render_mixins` (not implemented): modify the client chunk-meshing/render path to send non-selected background blocks through a translucent path using the configured opacity.
- `tests`: validate policy invariants without launching the game.

## Renderer integration requirements

The public `block_render_visibility` hook is unsuitable: Horizon documents that it makes the state draw nothing and hides its fluid layer and block entity. The chosen opacity behavior therefore needs a native rendering change, not that visibility hook.

The native mixin must be based on the actual source at the exact Horizon commit. It must:

1. preserve normal render layers for selected ores, fluids, and block entities;
2. route only eligible background block model quads to a translucent path;
3. apply user opacity to vertex/material alpha without modifying textures or gameplay block states;
4. preserve depth testing and translucent sorting;
5. trigger chunk-section remeshing when X-Ray, ore selection, or opacity changes;
6. restore vanilla behavior when X-Ray is disabled;
7. avoid modifying fluid meshes, including waterlogged states.

No guessed mixin target is included. Horizon's native mixin manifest requires the exact 40-character game commit and the matching horizon-mixins commit. The supplied nightly name contains only the seven-character commit prefix, so the full pin must be recovered from the installed SDK or the official release metadata.

## Current blockers to a loadable build

- No Rust/Cargo toolchain is installed in the current execution environment, so the foundation has not been compiled or tested here.
- The exact full Horizon commit and matching mixins commit have not been recovered from an SDK bundle.
- The renderer target function for the supplied commit has not yet been inspected; the mixin is deliberately not fabricated.
- The GitHub remote is configured at [Artantaus/horizon-xray](https://github.com/Artantaus/horizon-xray), and the foundation commits are pushed to `main`.

Once the SDK inputs are available, add the Horizon adapter and mixin files, pin the native manifest, run `cargo horizon-mod check` and `cargo horizon-mod build`, then test water/lava, block entities, custom ores, chunk reloads and toggle transitions in the game.
