<div align="center">

<img src="slate/images/icon.png" width="112" alt="Slate's icon">

# Slate's Xbox engine

**Your Xbox PC and Game Pass games, in [Slate](https://github.com/byaydenrx/Slate), on a Mac.**<br>
A fork of [MACxus](https://github.com/fladnaG86/MACxus), rebuilt around the newest Nexus as an engine for another app.

[**Get Slate**](https://github.com/byaydenrx/Slate/releases/latest) · [What works](#what-works) · [How it works](#how-it-works) · [What's different here](#whats-different-here) · [Build it](#build-it-yourself) · [Credits](#credits)

<img src="slate/images/game.webp" alt="TUNIC from Xbox in Slate, installed and ready to play">

</div>

This is the part of Slate that signs in to Xbox, downloads your PC games, and starts them with Xbox sign-in, cloud saves, and
achievements.

> [!IMPORTANT]
> **It's made for Slate and needs it.** It has no window of its own, and there's nothing here to install by hand: Slate downloads it
> when you add Xbox. Want an app that works without Slate? Get [the original MACxus](https://github.com/fladnaG86/MACxus).

> [!NOTE]
> Beta, and unofficial. It isn't affiliated with or supported by Microsoft or Xbox. You sign in with your own account on Microsoft's
> page, and only games you own or have with Game Pass start. No game files are included.

## Use it

1. Get [Slate](https://github.com/byaydenrx/Slate). You need an Apple silicon Mac with macOS 26 or later, and your own copy of
   [CrossOver](https://www.codeweavers.com/crossover).
2. On Home, click **Xbox**, and sign in on Microsoft's page.
3. Open a game, click **Install**, then **Play**.

<img src="slate/images/game-pass.webp" alt="Nine Sols from Game Pass in Slate, ready to install">

## What works

| | |
|---|---|
| **Library** | PC games you bought, and the ones in PC Game Pass |
| **Downloads** | Pause, resume, cancel, updates, and a choice of disk |
| **Playing** | Xbox sign-in, achievements, play time, and recently played on your profile |
| **Input** | Controllers, mouse, and keyboard, through GameInput and XInput |
| **Cloud saves** | Built in for games that use them, but hardly tried yet. If a save changed on two computers, it asks which to keep and backs up both |

**Played on a real account:** Stardew Valley, Hollow Knight, and Minecraft for Windows (Preview). That's a short list, so
[tell me](https://github.com/byaydenrx/Slate/issues) how others go. MACxus keeps
[reports of more games](docs/COMPATIBILITY.md), made with its own app and engine.

**Doesn't work**
- Games with anti-cheat.
- Games in Microsoft's newest kind of package (MSIXVC2). They download, but can't start yet.
- Installing add-ons you own. The engine can use them, but Slate has no button for it yet.
- Ubisoft's Game Pass games don't use this. Slate hands those to Ubisoft Connect.

## How it works

1. Slate asks **`xodus-cli`** to sign in, list your games, or download one. It talks to Microsoft.
2. When you click Play, it gets the game's license and starts it with your CrossOver.
3. The game asks **`xgameruntime.dll`** for Xbox sign-in, saves, and achievements, as it would on Windows.

- **`xodus-cli`** is a Mac program. It keeps your sign-in in the Keychain, gets licenses, downloads games, and starts them.
- **`xgameruntime.dll`** and a few other Windows files stand in for the parts of Windows that Xbox games expect. Slate copies them
  into a bottle of their own.

## What's different here

MACxus is a whole app, made from Xodus Nexus 0.3.11. Nexus has since been rewritten as separate parts for Linux. This fork brings the
new parts to the Mac, and leaves the window to Slate.

| | MACxus | This fork |
|---|---|---|
| **What it is** | An app | An engine for Slate |
| **Nexus backend** | The one from 0.3.11, with patches | 0.2.24 in Slate 0.1, 0.2.25 here |
| **XGameRuntime** | The older C version, with patches | The newer C++ version, January 2027 |
| **Wine** | Highball or CrossOver | CrossOver, set up by Slate |

**Slate 0.1 uses [0.2.24-mac.6](https://github.com/byaydenrx/MACxus/releases/tag/xbox-0.2.24-mac.6).** The source here is one step ahead, at
0.2.25-mac.7: it recovers interrupted updates, restores games missing from the library, and fixes a crash that could damage a save
when a game closes. It's out as a [test version](https://github.com/byaydenrx/MACxus/releases/tag/xbox-0.2.25-mac.7): it passes the same tests as
mac.6, but hasn't been played with yet.

Changes of our own, in [`slate/patches`](slate/patches):
- Sign-in and downloads that another app can show, with a Keychain entry of its own.
- Games show under recently played on Xbox, without a Linux launcher running beside them.
- GameInput with the mouse, and the touch keyboard's Windows class, which Minecraft needs.
- Windows files marked so that CrossOver uses them instead of its own.

The MACxus app's source is still here, kept up to date with the original. It isn't what Slate uses. Its page is now
[docs/README-macxus.md](docs/README-macxus.md).

## Build it yourself

You need Rust and a few tools: `brew install protobuf cmake autoconf bison mingw-w64`.

```bash
slate/build.sh
```

It fetches pinned sources, applies the patches, and puts everything in `slate/out`. More about each patch is in
[slate/README.md](slate/README.md). The finished backend source is also on the branch
[`nexus-backend-macos-0.2.25`](https://github.com/byaydenrx/MACxus/tree/nexus-backend-macos-0.2.25).

## Problems

- **Xbox games in Slate:** [Slate's issues](https://github.com/byaydenrx/Slate/issues).
- **The MACxus app:** [the original's issues](https://github.com/fladnaG86/MACxus/issues).
- Please don't send problems from here to Nexus or Xodus. They don't make this version.

## Credits

Nearly all of the hard work is theirs.

- **[MACxus](https://github.com/fladnaG86/MACxus)** by [Maurizio](https://github.com/fladnaG86), who brought Nexus to the Mac. The
  launch from a RAM disk, the Keychain entry, and the last-error fix began there. With
  [Nicolas Labiano](https://github.com/nicolabiano), [zachspartofaday](https://github.com/zachspartofaday), and contributors.
  If it's useful to you, [Maurizio is on Ko-fi](https://ko-fi.com/mauriziolante).
- **[Nexus](https://github.com/domsvoboda/nexus-backend)** by [Dominik Svoboda](https://github.com/domsvoboda) and contributors:
  the backend, the runtime, and the Wine changes used here
- **[Xodus](https://github.com/xodus-gaming/xodus)** by [Paweł Lidwin](https://github.com/imLinguin),
  [Vidi0](https://github.com/Vidi0), [ChristopherHX](https://github.com/ChristopherHX),
  [BellezaEmporium](https://github.com/BellezaEmporium), and contributors, where it all began
- **[XGameRuntime](https://github.com/xodus-gaming/xgameruntime)** by [Weather-OS](https://github.com/Weather-OS),
  [ChristopherHX](https://github.com/ChristopherHX), and contributors
- **[The Wine project](https://www.winehq.org)** and **[CodeWeavers](https://www.codeweavers.com)**
- **[nghttp2](https://github.com/nghttp2/nghttp2)** by [Tatsuhiro Tsujikawa](https://github.com/tatsuhiro-t) and contributors

The Slate parts are by [byaydenrx](https://github.com/byaydenrx), written with a lot of help from an AI coding assistant
([Claude](https://claude.com/claude-code)). Did I forget you? [Open an issue](https://github.com/byaydenrx/Slate/issues).

## License

[MIT](LICENSE) for MACxus and for Slate's scripts here. nexus-backend and its patches are GPL 3.0. XGameRuntime and Wine are LGPL 2.1,
and nghttp2 is MIT. Their texts are in every download. What the MACxus app uses is listed in
[docs/THIRD_PARTY.md](docs/THIRD_PARTY.md). Names and game art belong to their owners.
