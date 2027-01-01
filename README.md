# WingVIn-rdna2

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho). It is not the original project.**
> All credit for the program goes to the WingVIn and PengVIn authors, who do not make or support this fork.

- **Original repository:** https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho
- **Original source code:** `git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git`
- **Forked from:** WingVIn 0.1.22, commit `fbc70cfd`
- **WingVIn is itself a fork of** [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b)

This fork is WingVIn 0.1.22 set up for Radeon RX 6000 (RDNA 2) cards. Its settings are made for a 16:9 screen of 1920x1080, and [other screens](#other-screens) take one line. It was tested at 3440x1440. It adds five fixes from PengVIn to the program, and one mod with four more fixes.

## What differs from the original

### The program: five fixes from PengVIn

`WingVIn.exe` is **not the original program**. It is built from WingVIn 0.1.22 with five changes that PengVIn has and WingVIn 0.1.22 does not. If something goes wrong, try the original program before you report it to WingVIn: it is in the [release `v0.1.22`](../../releases/tag/v0.1.22) of this fork.

| Fix | What it does | Ported from |
|---|---|---|
| Released textures leave the card | Memory of a texture the title has let go is given back, even while the title sends an old command list again in every frame | PengVIn `d0ee89f1` |
| Steady descriptor sampling | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered FPS | PengVIn `0dde7f2f933a` |
| Real frames reach the screen sooner | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two | PengVIn `8c9e9535fa63` |
| Frame generation comes back | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start | PengVIn `6ec068915a6e` |
| The launcher's snow stops (new in r3) | The snow of the launcher's Christmas theme is no longer drawn behind the running title, see [The launcher's snow](#the-launchers-snow) | PengVIn `9f5ee179f` |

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
| `display.output` | unset (follows the screen) | `1920x1080` (new in r4) |
| `display.upscaler` | `title` (the game's own) | `fsr4` |
| `display.upscaler_quality` | `quality` | `quality` (67% of the width and height) |
| `display.frame_generation` | `off` | `xefg` (XeSS, 2x) |
| `display.frame_interval` | 10.0 ms (100 FPS) | 8.333 ms (120 FPS) |
| `display.fast_shaders` | `auto` | `true` (all the lighter RDNA 2 shaders) |
| `graphics.motion_blur` | unset | `false` (new in r4) |

Everything else keeps the original defaults. HDR is off again since r4, as in the original.

### Other screens

In `config.toml`, under `[display]`:

- **Another size, 21:9 included:** change `output`, for example to `"2560x1440"` or `"3440x1440"`, or delete the line to follow the screen.
- **HDR screen:** set `hdr = true`. Releases up to `v0.1.22-r3` also had `hdr_ui_white = 250.0`.

### Left out of this repository

Two mods bundled with WingVIn, Villain Wear and Spotify Radio, are not in this repository. See the original project for them.

## Benchmarks

Radeon RX 6900 XT, Ryzen 9 5900X, 32 GB, Windows 11, 3440x1440, HDR10, FSR 4 upscaling, 2x frame generation. "Rendered" leaves out generated frames. The tests below use different routes and settings, so compare figures only within one table. The runs of 1 January 2027 (all of 0.1.22, and the second one of 0.1.21) use the settings this fork had up to `v0.1.22-r3`: 3440x1440, HDR and motion blur at 0.5. The settings of r4 (1920x1080, no HDR, no motion blur) have not been benchmarked. The earlier runs had `display.fsr_sharpness` at 0.0 and `display.hdr_peak` at 400.

### Versions and settings

`benchmark --allow-fg` (Rush hour), one run for each figure. WingVIn switches mods off for this benchmark.

| WingVIn | Upscaling quality | Frame generation | Rendered FPS | Rendered, 1% low | Shown FPS |
|---|---|---|---|---|---|
| **0.1.22 with the four fixes (this fork)** | **Quality (2288x960)** | **XeSS** | **46.5, 45.7** | **34.3, 33.6** | **93.1, 91.4** |
| 0.1.22, original program | Quality (2288x960) | XeSS | 46.5, 46.5, 46.2, 45.6 | 33.2, 33.5, 33.8, 32.4 | 93.0, 93.0, 92.5, 91.3 |
| 0.1.21 with the four fixes | Quality (2288x960) | XeSS | 46.1, 45.4 | 30.2, 29.7 | 92.2, 90.8 |
| 0.1.17 | Quality (2288x960) | XeSS | 45.9 | 29.4 | 91.8 |
| 0.1.17 | Quality (2288x960) | FSR | 47.4 | not measured | 94.9 |
| 0.1.16 | Ultra Quality (2640x1104) | XeSS | 41.6 | 30.1 | 83.3 |
| 0.1.16 | Ultra Quality (2640x1104) | FSR | 42.5 | not measured | 84.9 |

- The runs with the four fixes were made with the program of `v0.1.22-r2`. This release adds a change to the launcher only. Rush hour was not run again with it.
- This version is level with the original 0.1.22: the four fixes cost nothing, and bring no gain in this benchmark. It is started without the launcher, so it does not show what the snow costs.
- It renders about as many frames as 0.1.21 and 0.1.17, and is steadier: the 1% low is about 13% higher than in 0.1.21 with the four fixes.
- The fourth run of the original program came right after a freeze of 5 seconds, see [Stability](#stability).
- WingVIn with its original default settings has not been benchmarked.
- Quality is about 10% faster than Ultra Quality with XeSS. The WingVIn version changed too, so part of that may come from 0.1.17.
- FSR frame generation is 2 to 3% faster than XeSS. Image quality was not compared.
- Avoid Native AA on a 16 GB card at this resolution: with 0.1.17 it ran out of video memory, froze for 11 seconds, and stayed slow until the game was restarted.

### The launcher's snow

The launcher of WingVIn 0.1.22 has a Christmas theme with falling snow, on by default. The original keeps drawing it behind the running title. Measured on 1 January 2027 on the camera route the launcher tunes with (30 seconds through the city by day), Quality, XeSS:

| | Snow behind the title (1 run) | Without it (3 runs) |
|---|---|---|
| Rendered FPS | 42.5 | **44.8, 45.0, 45.1** |
| Rendered, 1% low | 28.1 | **29.9, 31.5, 30.9** |
| Frames over 30 ms | 51 | **29, 14, 20** |
| What the launcher itself uses | 3.7% of the card, 95% of one processor core | no launcher open |

With this release, a title started with Play leaves the launcher at 0% of the card and 1% of one core. The snow comes back when the title closes.

With the original program, switch the snow off in Settings, Appearance, for the same effect.

### On the screen, and card memory

From the same runs. The waits are measured at the screen, generated frames included.

| | 0.1.22 with the four fixes (this fork) | 0.1.22, original program | 0.1.21 with the four fixes |
|---|---|---|---|
| Longest wait for a new picture in 5 seconds, median | **15.7, 16.3 ms** | 16.1, 16.5, 16.1, 16.6 ms | 23.4, 24.9 ms |
| Longest wait of the whole run | 27, 33 ms | 40, 34, 30, 32 ms | 51, 63 ms |
| Most card memory used | 12,443, 12,432 MB | 12,871, 12,427, 12,459, 12,436 MB | 13,385, 13,336 MB |

### How the program is built

The first 0.1.22 release of this fork had the original program, without the fixes: every program built here had lower 1% lows than the original, even from the unchanged source. The way it was built was the cause. The original seems to be built with a profile recorded in the title (PGO), which the project's own `build-windows.ps1` does not do. Since `v0.1.22-r2` the program is built with such a profile, and the difference is gone. This release uses the profile of `v0.1.22-r2`: only functions of the launcher's window changed since.

Same PC, settings and benchmark, all on 1 January 2027:

| Program | Runs | Rendered FPS | Rendered, 1% low | Frames over 30 ms |
|---|---|---|---|---|
| **Built here with a profile, the four fixes (this fork)** | 2 | 45.7 and 46.5 | **33.6 and 34.3** | **18 and 25** |
| Original 0.1.22 | 4 | 45.6 to 46.5 | 32.4 to 33.8 | 20 to 39 |
| Built here without a profile, source unchanged | 1 | 46.3 | 31.3 | 51 |
| Built here without a profile, all or some of the changes | 5 | 45.4 to 46.4 | 29.7 to 31.4 | 46 to 87 |

- Three runs that were cut short are left out.
- The first run of this fork's program used an earlier build of the same source and profile. The released file differs only in the folder names of the build PC, which were taken out.
- The program in v0.1.21 of this fork was built without a profile, so it probably had the same weakness. The original 0.1.21 was never measured.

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

Four automatic runs of `v0.1.22-r2`, without a crash: three of Rush hour, one of them cut short by the freeze below, and one of 52 aims with the mod, whose four fixes were all in place. The program of this release had two runs of the short route and two starts into the title, without a crash or a freeze. Sessions played by hand have not been tested yet.

**Known: freezes of about 5 seconds.** WingVIn 0.1.22 can stand still for about 5 seconds and then go on, with the original program as well. It happened in 2 of 19 automatic runs here, once with each program, 40 seconds after the start. The driver turns down a block of 16 MB although 2 GB of card memory is free, and the program waits before it takes another place. Players with RX 9000 and RX 7000 cards have reported such freezes to WingVIn (issue 15), some of them longer. They are not fixed yet.

## Install

1. Download this repository, then put `WingVIn.exe` from the [latest release](../../releases/latest) in the same folder. It is too large for the repository itself.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

To update from an older version of this fork, replace everything except your `saves` folder and `config.toml`, and take the new `WingVIn.exe` as well. Do not use the launcher's own updates: they would most likely put the original program back.

See [README.txt](README.txt) for WingVIn's own requirements and instructions, and [KEYBINDS.txt](KEYBINDS.txt) for the keys.

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod and of the five fixes, benchmark runs and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt). The source code of the program in the latest release is WingVIn's commit `fbc70cfd` with the two patches in [engine-source](engine-source). [CREDITS.txt](CREDITS.txt) names the projects WingVIn is made from. The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
