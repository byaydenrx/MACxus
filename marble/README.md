# Xbox games in Marble

This fork updates the part of MACxus that does the work, and makes it usable from another app: [Marble](https://github.com/byaydenrx/Marble), a game launcher for the Mac.

MACxus comes from Xodus Nexus 0.3.11. That project has since become [nexus-launcher](https://github.com/domsvoboda/nexus-launcher), a new program for Linux only. Its engine, [nexus-backend](https://github.com/domsvoboda/nexus-backend), is a separate program, so that is what was brought to the Mac here, at version 0.2.24. The new Linux interface isn't ported: Marble is the interface.

**The MACxus app in the rest of this repository is unchanged** and still uses the backend it came with.

## What's here

- `patches/nexus-backend`: the changes for macOS. The first carries MACxus's own Mac patches forward to 0.2.24. The others let another app show the sign-in, keep its own Keychain entry, and start and stop games.
- `patches/nexus-wine.patch`: MACxus's fix for the last-error value on macOS, for the newer source.
- `build.sh`: builds everything from pinned sources. The Windows files are `xgameruntime`, `libnghttp2`, `winhttp`, `windows.web`, `twinapi.appcore`, and `gamingtcui`.
- The patched backend's full source is also on the branch [`nexus-backend-macos`](https://github.com/byaydenrx/MACxus/tree/nexus-backend-macos). Its account-free tests: `./scripts/test-macos.sh`.

## Good to know

- Unofficial. Not affiliated with Microsoft, Xbox, MACxus, or Nexus. You sign in with your own Microsoft account, on Microsoft's page, and only games you own or have with Game Pass start.
- Games with anti-cheat don't run. Games in Microsoft's newest package kind (MSIXVC2) can be downloaded but not started yet.
- The backend's tests pass on a Mac. Playing real games with this version hasn't been tested yet.

## Licenses

nexus-backend and its patches: GPL-3.0. nexus-xgameruntime and Wine: LGPL-2.1. nghttp2: MIT. The scripts and text in this folder: MIT, like MACxus.
