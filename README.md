# WingVIn-rdna2-21x9

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho). It is not the original project.**
> All credit for the program goes to the WingVIn and PengVIn authors, who do not make or support this fork.

- **Original repository:** https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho
- **Original source code:** `git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git`
- **Forked from:** WingVIn 0.1.21, commit `602a0a24`
- **WingVIn is itself a fork of** [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b)

This fork is WingVIn 0.1.21 set up for Radeon RX 6000 (RDNA 2) cards and 21:9 screens. It adds four fixes from PengVIn to the program, and one mod with four more fixes.

## What differs from the original

### The program: four fixes from PengVIn

`WingVIn.exe` is **not the original program**. It is built from WingVIn 0.1.21 with four changes that PengVIn has and WingVIn 0.1.21 does not. If something goes wrong, try the original program before you report it to WingVIn.

| Fix | What it does | Ported from |
|---|---|---|
| Released textures leave the card | Memory of a texture the title has let go is given back, even while the title sends an old command list again in every frame | PengVIn `d0ee89f1` |
| Steady descriptor sampling | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered FPS | PengVIn `0dde7f2f933a` |
| Real frames reach the screen sooner | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two | PengVIn `8c9e9535fa63` |
| Frame generation comes back | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start | PengVIn `6ec068915a6e` |

[engine-source](engine-source) has the changes and how to build the program again.

**Do not update from the launcher.** It would most likely put the original program back, without these fixes.

### Code added: the "Aim, shadows and trees" mod

A separate library in `mods/aim-shadows-trees`, with its source code in [mod-source/aim-shadows-trees](mod-source/aim-shadows-trees). It changes a few instructions of the title in memory at start-up. Each fix has its own switch.

| Fix | Original behaviour | With the mod | Ported from |
|---|---|---|---|
| Smooth aiming | Taking aim asks for the whole scene in finer detail at once | Keeps the level of detail from before aiming; far objects seen through a scope may be simpler | PengVIn `d6752affc` |
| Fence and palm shadows | Shadows break up into dots while the camera moves | Shadows stay smooth | mandy `8f69786b`, `4f7986dd` |
| Smoother tree transitions | A far tree turns into its detailed model over 5 m | Over 10 m | tequila `ab869c2b5` |
| Textures for the size shown (new in 1.1.0) | With an upscaler, textures are chosen for the smaller picture it starts from | Chosen for the size of the screen: 1.5 times as fine in Quality, 2 in Performance, and less again as the card fills up | tequila `6c821b9a6`, after LarpSandwich Native by MochaMishu |

### Settings changed in `config.toml`

| Setting | Original default | This fork |
|---|---|---|
| `display.upscaler` | `title` (the game's own) | `fsr4` |
| `display.upscaler_quality` | `quality` | `quality` (2288x960 at 3440x1440) |
| `display.frame_generation` | `off` | `xefg` (XeSS, 2x) |
| `display.frame_interval` | 10.0 ms (100 FPS) | 8.333 ms (120 FPS) |
| `display.fast_shaders` | `auto` | `true` (all the lighter RDNA 2 shaders) |
| `display.hdr` | `false` | `true` (peak brightness as the display reports it, 250 nits menus) |
| `graphics.motion_blur_scale` | unset | 0.5 |

Everything else keeps the original defaults.

### Left out of this repository

Two mods bundled with WingVIn, Villain Wear and Spotify Radio, are not in this repository. See the original project for them.

## Benchmarks

Radeon RX 6900 XT, Ryzen 9 5900X, 32 GB, Windows 11, 3440x1440, HDR10, FSR 4 upscaling, 2x frame generation. "Rendered" leaves out generated frames. The three tests below use different routes and settings, so compare figures only within one table. All runs were made with `display.fsr_sharpness` at 0.0 and `display.hdr_peak` at 400; this fork now uses the original defaults for both (0.2, and the display's own peak).

### Versions and settings

`benchmark --allow-fg` (Rush hour), one run each. WingVIn switches mods off for this benchmark.

| WingVIn | Upscaling quality | Frame generation | Rendered FPS | Rendered, 1% low | Shown FPS |
|---|---|---|---|---|---|
| **0.1.21 with the four fixes** | **Quality (2288x960)** | **XeSS (this fork)** | **46.1** | **30.2** | **92.2** |
| 0.1.17 | Quality (2288x960) | XeSS | 45.9 | 29.4 | 91.8 |
| 0.1.17 | Quality (2288x960) | FSR | 47.4 | not measured | 94.9 |
| 0.1.16 | Ultra Quality (2640x1104) | XeSS | 41.6 | 30.1 | 83.3 |
| 0.1.16 | Ultra Quality (2640x1104) | FSR | 42.5 | not measured | 84.9 |

- This version is as fast as 0.1.17: the difference is too small to count on one run each. The four fixes are about card memory and steadiness, not speed.
- **The original 0.1.21 has not been benchmarked**, so this table does not show what the four fixes do on their own. The same goes for WingVIn with its original default settings.
- Quality is about 10% faster than Ultra Quality with XeSS. The WingVIn version changed too, so part of that may come from 0.1.17.
- FSR frame generation is 2 to 3% faster than XeSS. Image quality was not compared.
- Avoid Native AA on a 16 GB card at this resolution: with 0.1.17 it ran out of video memory, froze for 11 seconds, and stayed slow until the game was restarted.

### Textures for the size shown

`run --bench aim` (52 aims at seven places), WingVIn 0.1.21 with the four fixes, mod 1.1.0, Quality, XeSS. Two runs each, in the order off, on, on, off. The mod's other three fixes are on in all four.

| | Switched off | Switched on |
|---|---|---|
| Rendered FPS while aiming | 48.8 and 48.7 | 48.4 and 48.7 |
| 1% low | 35.0 and 34.8 | 33.6 and 34.2 |
| Most card memory used by the program | 12,832 and 12,864 MB | 12,744 and 12,775 MB |

It costs about 0.4%, less than the difference between two equal runs. Small writing and worn surfaces are sharper in places; the rest of the picture hardly changes. Sharpness was compared on two still views only, not in motion.

### Smooth aiming

`run --bench aim`, WingVIn 0.1.17, mod 1.0.0, Ultra Quality, XeSS. Same settings on both sides; only the mod changes.

| | Original, no mod | With the mod |
|---|---|---|
| Rendered FPS, average | 44.2 (3 runs) | **44.8** (4 runs) |
| Frames slower than 33 ms | 15 of 3,469 | **2 of 3,500** |
| Slowest frame | 92 ms | **36 ms** |

The gain is in stutter when taking aim, not in average speed. Slow frames were counted on one run without the mod and two with it (2 of 3,500 and 2 of 3,515). With the mod but its aiming fix switched off, there were 10 of 3,502. The effect on shadows and trees has not been measured.

### Stability

13 automatic runs of this version in a row without a crash. One of them lasted 18 minutes, with 64 moves between seven places by day and by night. Long sessions played by hand have not been tested yet.

## Install

1. Download this repository, then put `WingVIn.exe` from the [release of the same version](../../releases) in the same folder. It is too large for the repository itself.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

To update from an older version of this fork, replace everything except your `saves` folder and `config.toml`, and take the new `WingVIn.exe` as well.

See [README.txt](README.txt) for WingVIn's own requirements and instructions, and [KEYBINDS.txt](KEYBINDS.txt) for the keys.

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod and of the four fixes, benchmark runs and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt). The source code of the program in Releases is WingVIn's commit `602a0a24` with the patch in [engine-source](engine-source). [CREDITS.txt](CREDITS.txt) names the projects WingVIn is made from. The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
