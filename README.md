# WingVIn-rdna2

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho), not the original project.**
> All credit for the program goes to the WingVIn and [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b) authors, who do not make or support this fork.

WingVIn 0.1.23 set up for Radeon RX 6000 (RDNA 2) cards: a sharper picture far away, less card memory for ray tracing, and fixes from PengVIn. The picture follows your screen, 16:9 or 21:9. Tested on an RX 6900 XT at 3440x1440 only.

## Install

1. Download this repository, then put `WingVIn.exe` from the [latest release](../../releases/latest) in the same folder.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

**To update**, replace everything except `saves` and `config.toml`, and take the new `WingVIn.exe` too. **Do not update from the launcher**: it would most likely put the original program back.

[README.txt](README.txt) has WingVIn's own requirements, [KEYBINDS.txt](KEYBINDS.txt) the keys.

## What differs from the original

**The program** ([details, source and how to build it](engine-source))

- Sharper far away: haze, distant ground, roads, walls and lawns are no longer blurred. Power lines stay whole while the camera turns, but look a little paler.
- Textures are asked for from farther off while the card has room. Whether they arrive earlier to the eye has not been confirmed.
- Ray tracing takes about 30% less card memory.
- Four fixes from PengVIn: card memory given back, steadier slow frames, real frames sent sooner, and frame generation that comes back after a pause.

**The settings** in `config.toml`

- FSR 4 in Quality, XeSS 2x frame generation, a limit of 120 FPS and the lighter RDNA 2 shaders.
- Sharpness at 0.7, sharper flat pictures far away, no motion blur and no heat haze.

**The mod "Aim, shadows and trees" is included, but switched off** ([details, costs and origins](mods/aim-shadows-trees/README.md), [source](mod-source/aim-shadows-trees)). Its finer models cost about 4% of the frame rate at the settings tried, and hardly showed on still pictures. To use it, switch it on in the launcher's Mods page, or write `aim-shadows-trees = true` in `mods\.pengvin\state.toml`.

The files of two bundled mods, Villain Wear and Spotify Radio, are left out of this repository, but `WingVIn.exe` still contains both.

## Settings you may want to change

| Under `[display]` in `config.toml` | For |
|---|---|
| `hdr = true` | An HDR screen |
| `output = "1920x1080"` | A fixed size instead of the screen's |

## Performance

RX 6900 XT, Ryzen 9 5900X, 3440x1440, FSR 4 Quality, XeSS 2x, HDR on, mods off. Same settings for all, two runs each:

| 30 seconds through the city | Rendered FPS | 1% low | Frames over 30 ms, of about 1,370 |
|---|---|---|---|
| Original 0.1.23 | 46.0, 46.2 | 35.4, 35.3 | 1, 1 |
| **This fork, r6** | **45.6, 45.7** | **34.7, 35.3** | **3, 0** |
| This fork, r5 (0.1.22) | 45.4, 45.1 | 29.8, 30.0 | 28, 20 |

- **r6 is not faster than the original 0.1.23.** It costs about 1% on this route, and nothing that shows in a second test where the camera turns at two places.
- **The far fewer slow frames since r5 come from WingVIn 0.1.23 itself**, not from this fork.
- **The card's 16 GB are almost full** at 3440x1440: up to 15.5 GB in use, with the original program as well.

Generated frames come on top. All measurements are in [BENCHMARKS.md](BENCHMARKS.md).

**Not played by hand yet.** r6 has only had automatic runs of a minute or two, without a crash. One question is open about the card itself: see [Stability](BENCHMARKS.md#stability).

If something goes wrong, try the original WingVIn before you report it to WingVIn, or go back to [release `v0.1.22-r5`](../../releases/tag/v0.1.22-r5).

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod and the fixes, sharper picture far away, benchmarks and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt) and [CREDITS.txt](CREDITS.txt). The program is built from commit `8c886d3b` of the [original source](https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git) with the patches in [engine-source](engine-source). The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
