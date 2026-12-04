# Set up the Horizon X-Ray development game

## Selected target

- Launcher: Horizon Launcher `0.2.109-mirror.3`
- Minecraft: Java Edition `26.3`
- Nightly: `2026-11-22 · f1bb66f`
- Full Horizon commit: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
- Exact Mod SDK: `sdk-f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
- Horizon Mixins: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

The launcher release notes say mirror.3 can install the 2026-11-22 Nightly, Horizon 0.2.97, and the exact-build SDK for that Nightly. Native mods built by that mirror launcher target this Nightly.

## Preserve the previous game

Do not delete or overwrite the existing `6d765e0` Nightly, worlds, or launcher data folder.

## Install the target Nightly

1. Open Horizon Launcher.
2. Open the **Versions** page.
3. Find **Nightly 2026-11-22 · f1bb66f** (the mirror build).
4. Choose **Install**. Do not choose the `native-fdc87ae...` build currently shown in the About screenshot.
5. Keep the previous instance/version installed. If the launcher offers a separate instance/profile, create one named `Horizon X-Ray Dev` and use the new Nightly there.
6. Select the newly installed `f1bb66f` Nightly for the development instance and start it once.

The launcher's official install documentation says versions can be installed and selected from the Versions page. The mirror release notes identify the exact Nightly and SDK available in this launcher build.

## Confirm before coding against the SDK

After launching the new version, check the version string shown by the game or launcher. It must say **Nightly 2026-11-22 · f1bb66f** (full commit begins `f1bb66f353...`).

The About page may still show the launcher's version and the currently selected/installed game build separately. Do not treat the launcher version itself as proof that the correct game build is selected.

## If f1bb66f is not listed

Do not select a different Nightly as a substitute. The exact-build SDK must match the game commit. Send a screenshot of the Versions page and we can diagnose the mirror catalog/instance selection before proceeding.
