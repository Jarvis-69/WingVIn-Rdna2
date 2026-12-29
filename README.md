# WingVIn-rdna2-21x9

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho). It is not the original project.**
> All credit for the program goes to the WingVIn and PengVIn authors, who do not make or support this fork.

- **Original repository:** https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho
- **Original source code:** `git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git`
- **Forked from:** WingVIn 0.1.17, commit `246e034a`
- **WingVIn is itself a fork of** [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b)

This fork is WingVIn 0.1.17 set up for Radeon RX 6000 (RDNA 2) cards and 21:9 screens, plus one mod with three fixes.

## What differs from the original

### The program: nothing

`WingVIn.exe` is the original 0.1.17 build, unchanged. This fork does not patch or rebuild WingVIn's own code. The differences are the mod and the settings below.

### Code added: the "Aim, shadows and trees" mod

A separate library in `mods/aim-shadows-trees`, with its source code in [mod-source/aim-shadows-trees](mod-source/aim-shadows-trees). It changes a few instructions of the title in memory at start-up. Each fix has its own switch.

| Fix | Original behaviour | With the mod | Ported from |
|---|---|---|---|
| Smooth aiming | Taking aim asks for the whole scene in finer detail at once | Keeps the level of detail from before aiming; far objects seen through a scope may be simpler | PengVIn `d6752affc` |
| Fence and palm shadows | Shadows break up into dots while the camera moves | Shadows stay smooth | mandy `8f69786b`, `4f7986dd` |
| Smoother tree transitions | A far tree turns into its detailed model over 5 m | Over 10 m | tequila `ab869c2b5` |

### Settings changed in `config.toml`

| Setting | Original default | This fork |
|---|---|---|
| `display.upscaler` | `title` (the game's own) | `fsr4` |
| `display.upscaler_quality` | `quality` | `quality` (2288x960 at 3440x1440) |
| `display.fsr_sharpness` | 0.2 | 0.0 |
| `display.frame_generation` | `off` | `xefg` (XeSS, 2x) |
| `display.frame_interval` | 10.0 ms (100 FPS) | 8.333 ms (120 FPS) |
| `display.fast_shaders` | `auto` | `true` (all the lighter RDNA 2 shaders) |
| `display.hdr` | `false` | `true` (400 nits peak, 250 nits menus) |
| `display.perf_hud` | `off` | `fps` |
| `graphics.motion_blur_scale` | unset | 0.5 |
| `title.first_person` | `true` | `false` |

Everything else keeps the original defaults.

### Left out of this repository

Two mods bundled with WingVIn, Villain Wear and Spotify Radio, are not in this repository. See the original project for them.

## Benchmarks

Radeon RX 6900 XT, Ryzen 9 5900X, 32 GB, Windows 11, 3440x1440, HDR10, FSR 4 upscaling, 2x frame generation. "Rendered" leaves out generated frames.

### Original behaviour against the mod

WingVIn 0.1.17, `run --bench aim` (52 aims at seven places), Ultra Quality, XeSS. Same settings on both sides; only the mod changes.

| | Original, no mod | With the mod |
|---|---|---|
| Rendered FPS, average | 44.2 (3 runs) | **44.8** (4 runs) |
| Frames slower than 33 ms | 15 of 3,469 | **2 of 3,500** |
| Slowest frame | 92 ms | **36 ms** |

The gain is in stutter when taking aim, not in average speed. Slow frames were counted on one run without the mod and two with it (2 of 3,500 and 2 of 3,515). With the mod but its aiming fix switched off, there were 10 of 3,502. These runs used version 1.0.0 of the mod; 1.0.1 only translates its texts. The effect on shadows and trees has not been measured.

### Effect of the settings

`benchmark --allow-fg` (Rush hour), one run each, without mods.

| WingVIn | Upscaling quality | Frame generation | Rendered FPS | Shown FPS |
|---|---|---|---|---|
| 0.1.16 | Ultra Quality (2640x1104) | XeSS | 41.6 | 83.3 |
| 0.1.16 | Ultra Quality (2640x1104) | FSR | 42.5 | 84.9 |
| **0.1.17** | **Quality (2288x960)** | **XeSS (this fork)** | **45.9** | **91.8** |
| 0.1.17 | Quality (2288x960) | FSR | 47.4 | 94.9 |

- Quality is about 10% faster than Ultra Quality with XeSS. The WingVIn version changed too, so part of that may come from 0.1.17.
- FSR frame generation is 2 to 3% faster than XeSS. Image quality was not compared.
- **WingVIn with its original default settings has not been benchmarked**, so this table does not show how much faster or slower this fork is than the original.
- Avoid Native AA on a 16 GB card at this resolution: it ran out of video memory, froze for 11 seconds, and stayed slow until the game was restarted.

## Install

1. Download this repository, then put `WingVIn.exe` from [Releases](../../releases) in the same folder. It is too large for the repository itself.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

See [README.txt](README.txt) for WingVIn's own requirements and instructions, and [KEYBINDS.txt](KEYBINDS.txt) for the keys.

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod, benchmark runs and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt). [CREDITS.txt](CREDITS.txt) names the projects WingVIn is made from. The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
