# WingVIn-rdna2-21x9

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho). It is not the original project.**
> All credit for the program goes to the WingVIn and PengVIn authors, who do not make or support this fork.

- **Original repository:** https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho
- **Original source code:** `git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git`
- **Forked from:** WingVIn 0.1.22, commit `fbc70cfd`
- **WingVIn is itself a fork of** [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b)

This fork is WingVIn 0.1.22 set up for Radeon RX 6000 (RDNA 2) cards and 21:9 screens. It adds one mod, with four fixes taken from other ports.

## What differs from the original

### The program: nothing

`WingVIn.exe` is the **original 0.1.22 program, unchanged**. Version 0.1.21 of this fork had a program of its own, with four fixes from PengVIn. They are not in this version, because every program built here was less steady than the original: see [Why the four fixes are gone](#why-the-four-fixes-are-gone).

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

Radeon RX 6900 XT, Ryzen 9 5900X, 32 GB, Windows 11, 3440x1440, HDR10, FSR 4 upscaling, 2x frame generation. "Rendered" leaves out generated frames. The tests below use different routes and settings, so compare figures only within one table. The runs of 1 January 2027 (all of 0.1.22, and the second one of 0.1.21) use the settings of this fork. The earlier ones had `display.fsr_sharpness` at 0.0 and `display.hdr_peak` at 400.

### Versions and settings

`benchmark --allow-fg` (Rush hour), one run for each figure. WingVIn switches mods off for this benchmark.

| WingVIn | Upscaling quality | Frame generation | Rendered FPS | Rendered, 1% low | Shown FPS |
|---|---|---|---|---|---|
| **0.1.22, original program (this fork)** | **Quality (2288x960)** | **XeSS** | **46.5, 46.5, 46.2** | **33.2, 33.5, 33.8** | **93.0, 93.0, 92.5** |
| 0.1.21 with the four fixes | Quality (2288x960) | XeSS | 46.1, 45.4 | 30.2, 29.7 | 92.2, 90.8 |
| 0.1.17 | Quality (2288x960) | XeSS | 45.9 | 29.4 | 91.8 |
| 0.1.17 | Quality (2288x960) | FSR | 47.4 | not measured | 94.9 |
| 0.1.16 | Ultra Quality (2640x1104) | XeSS | 41.6 | 30.1 | 83.3 |
| 0.1.16 | Ultra Quality (2640x1104) | FSR | 42.5 | not measured | 84.9 |

- This version renders about as many frames as the two before it. It is steadier: the 1% low is about 12% higher than in 0.1.21 with the four fixes.
- WingVIn with its original default settings has not been benchmarked.
- Quality is about 10% faster than Ultra Quality with XeSS. The WingVIn version changed too, so part of that may come from 0.1.17.
- FSR frame generation is 2 to 3% faster than XeSS. Image quality was not compared.
- Avoid Native AA on a 16 GB card at this resolution: with 0.1.17 it ran out of video memory, froze for 11 seconds, and stayed slow until the game was restarted.

### What the screen shows

From the same runs, generated frames included.

| | 0.1.22, original program | 0.1.21 with the four fixes |
|---|---|---|
| Shown FPS, 1% low | **72.3, 71.0, 72.3** | 58.4, 58.2 |
| Longest wait for a new picture in 5 seconds, median | **16.1, 16.5, 16.1 ms** | 23.4, 24.9 ms |
| Longest wait of the whole run | 40, 34, 30 ms | 51, 63 ms |
| Most card memory used | 12,871, 12,427, 12,459 MB | 13,385, 13,336 MB |

### Why the four fixes are gone

0.1.22 was built from its source with the project's own `build-windows.ps1` settings, with and without the fixes, then compared with the original program. Same PC, settings and benchmark, all on the same day. Two runs that the benchmark's own route cut short are left out.

| Program | Runs | Rendered FPS | Rendered, 1% low | Shown, 1% low |
|---|---|---|---|---|
| **Original 0.1.22** | 3 | 46.2 to 46.5 | **33.2 to 33.8** | **71.0 to 72.3** |
| Built here, source unchanged | 1 | 46.3 | 31.3 | 68.6 |
| Built here, with all or some of the changes | 5 | 45.4 to 46.4 | 29.7 to 31.4 | 61.1 to 68.8 |

The fixes are not the cause: the unchanged source loses about as much when it is built the same way. The original program seems to be built with a profile recorded in the title (PGO), which the script does not do. Until the fixes can be built like that, the original program is the better choice.

The program in v0.1.21 of this fork was built with the same settings, so it probably had the same weakness. The original 0.1.21 was never measured.

[engine-source](engine-source) has the changes as they were tested.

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

Five automatic runs of this version, without a crash or a driver error: four of Rush hour, and one of 52 aims with the mod, whose four fixes were all in place. One Rush hour run stopped early because the player missed the door of the car. Sessions played by hand have not been tested yet.

## Install

1. Download this repository, then put `WingVIn.exe` from the [release of the same version](../../releases) in the same folder. It is too large for the repository itself.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

To update from an older version of this fork, replace everything except your `saves` folder and `config.toml`, and take the new `WingVIn.exe` as well. The launcher's own updates have not been tried with this fork.

See [README.txt](README.txt) for WingVIn's own requirements and instructions, and [KEYBINDS.txt](KEYBINDS.txt) for the keys.

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod and of the fixes, benchmark runs and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt). The source code of the program in Releases is WingVIn's commit `fbc70cfd`. [CREDITS.txt](CREDITS.txt) names the projects WingVIn is made from. The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
