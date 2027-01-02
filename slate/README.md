# Inside Slate's Xbox engine

How the engine is put together. What it does, what works, and who made it are on [the main page](../README.md).

Built from [nexus-backend](https://github.com/domsvoboda/nexus-backend) 0.2.25, [nexus-xgameruntime](https://github.com/domsvoboda/nexus-xgameruntime) of January 1, 2027, parts of [nexus-wine](https://github.com/domsvoboda/nexus-wine), and nghttp2. `build.sh` has the exact commits.

## What's here

- `patches/nexus-backend`: the changes for macOS. The first carries MACxus's own Mac patches forward to 0.2.25. The others let another app show the sign-in, keep its own Keychain entry, and start and stop games.
- `patches/nexus-wine.patch`: MACxus's fix for the last-error value on macOS, for the newer source, and an `ApiInformation` class that answers "not present" instead of "not implemented". Minecraft asks it about sharing, and ended when CrossOver's own returned an error. It also finishes `GameInput` for games like it: version 2 of the interface, the mouse, the details of a device, and a file version that always wins over Microsoft's own redistributable, whose service can't run in Wine. And `CoreInputView`, the touch keyboard's class, answers every call: Minecraft ends when hiding or showing it returns an error, as CrossOver's own does.
- `build.sh`: builds everything from pinned sources, and takes Wine's "builtin" mark off the Windows files, because Wine skips a marked file that it doesn't have itself. The Windows files are `xgameruntime`, `libnghttp2`, `winhttp`, `windows.web`, `twinapi.appcore`, `gamingtcui`, `windows.ui.core.textinput`, `gameinput`, and `gameinputpads` (Wine's `xinput1_3` with the reports `gameinput` reads).
- `patches/nexus-xgameruntime.patch`: tells Xbox what you're playing. The runtime signs that for a launcher that listens on its game invitation bridge; without one, the game now sends it itself. Otherwise a game that doesn't report on its own never shows under recently played.
- The patched backend's full source is also on the branch [`nexus-backend-macos-0.2.25`](https://github.com/byaydenrx/MACxus/tree/nexus-backend-macos-0.2.25) (0.2.24 is on `nexus-backend-macos`). Its account-free tests: `./scripts/test-macos.sh`.

## Checked

- The backend's account-free tests pass on a Mac.
- The runtime's own tests run under CrossOver's Wine. Six of its programs fail or don't finish there, the same six as in the build before.
- mac.7, the version here, is out as a test version: it hasn't been tried with a real account yet. mac.6, which Slate 0.1 uses, has: signing in, downloading, and playing. Its source is the tag `xbox-0.2.24-mac.6`.

## Licenses

nexus-backend and its patches: GPL-3.0. nexus-xgameruntime and Wine: LGPL-2.1. nghttp2: MIT. The scripts and text in this folder: MIT, like MACxus.
