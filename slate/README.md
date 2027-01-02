# Xbox games in Slate

This is the engine behind the Xbox store (Beta) in [Slate](https://github.com/byaydenrx/Slate), a game launcher for the Mac. **It's made for Slate and needs it.** On its own it's a command line program without a window, and the games need the Windows setup that Slate makes with your copy of CrossOver.

This fork updates the part of MACxus that does the work, and makes it usable from another app.

MACxus comes from Xodus Nexus 0.3.11. That project has since become [nexus-launcher](https://github.com/domsvoboda/nexus-launcher), a new program for Linux only. Its engine, [nexus-backend](https://github.com/domsvoboda/nexus-backend), is a separate program, so that is what was brought to the Mac here, at version 0.2.24. The new Linux interface isn't ported: Slate is the interface.

**The MACxus app in the rest of this repository is unchanged** and still uses the backend it came with.

## What's here

- `patches/nexus-backend`: the changes for macOS. The first carries MACxus's own Mac patches forward to 0.2.24. The others let another app show the sign-in, keep its own Keychain entry, and start and stop games.
- `patches/nexus-wine.patch`: MACxus's fix for the last-error value on macOS, for the newer source, and an `ApiInformation` class that answers "not present" instead of "not implemented". Minecraft asks it about sharing, and ended when CrossOver's own returned an error. It also finishes `GameInput` for games like it: version 2 of the interface, the mouse, the details of a device, and a file version that always wins over Microsoft's own redistributable, whose service can't run in Wine. And `CoreInputView`, the touch keyboard's class, answers every call: Minecraft ends when hiding or showing it returns an error, as CrossOver's own does.
- `build.sh`: builds everything from pinned sources, and takes Wine's "builtin" mark off the Windows files, because Wine skips a marked file that it doesn't have itself. The Windows files are `xgameruntime`, `libnghttp2`, `winhttp`, `windows.web`, `twinapi.appcore`, `gamingtcui`, `windows.ui.core.textinput`, `gameinput`, and `gameinputpads` (Wine's `xinput1_3` with the reports `gameinput` reads).
- `patches/nexus-xgameruntime.patch`: tells Xbox what you're playing. The runtime signs that for a launcher that listens on its game invitation bridge; without one, the game now sends it itself. Otherwise a game that doesn't report on its own never shows under recently played.
- The patched backend's full source is also on the branch [`nexus-backend-macos`](https://github.com/byaydenrx/MACxus/tree/nexus-backend-macos). Its account-free tests: `./scripts/test-macos.sh`.

## Good to know

- Unofficial. Not affiliated with Microsoft, Xbox, MACxus, or Nexus. You sign in with your own Microsoft account, on Microsoft's page, and only games you own or have with Game Pass start.
- Games with anti-cheat don't run. Games in Microsoft's newest package kind (MSIXVC2) can be downloaded but not started yet.
- The backend's tests pass on a Mac. Signing in, downloading, and starting a game have worked with a real account. Few games have been tried, so expect rough edges.

## Problems

With Xbox games in Slate: [Slate's issues](https://github.com/byaydenrx/Slate/issues). With the MACxus app: [the original's issues](https://github.com/fladnaG86/MACxus/issues).

## Licenses

nexus-backend and its patches: GPL-3.0. nexus-xgameruntime and Wine: LGPL-2.1. nghttp2: MIT. The scripts and text in this folder: MIT, like MACxus.
