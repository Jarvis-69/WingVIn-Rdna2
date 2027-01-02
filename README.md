# WingVIn-rdna2

> **This is an unofficial fork of [WingVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho), not the original project.**
> All credit for the program goes to the WingVIn and [PengVIn](https://radicle.network/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b) authors, who do not make or support this fork.

WingVIn 0.1.22 set up for Radeon RX 6000 (RDNA 2) cards: a sharper picture far away, fixes from PengVIn, and a mod. The picture follows your screen, 16:9 or 21:9. Tested on an RX 6900 XT at 3440x1440 only.

## Install

1. Download this repository, then put `WingVIn.exe` from the [latest release](../../releases/latest) in the same folder.
2. In `config.toml`, set `game` to the folder of your own dump of the title. Nothing of the title is provided here.
3. Start `WingVIn.exe`. The first start prepares all shaders and takes a few minutes.

**To update**, replace everything except `saves` and `config.toml`, and take the new `WingVIn.exe` too. **Do not update from the launcher**: it would most likely put the original program back.

[README.txt](README.txt) has WingVIn's own requirements, [KEYBINDS.txt](KEYBINDS.txt) the keys.

## What differs from the original

**The program** ([details, source and how to build it](engine-source))

- Sharper far away: haze, distant ground, roads, walls and lawns are no longer blurred, and power lines no longer smear.
- Textures are asked for from farther off while the card has room. Whether they arrive earlier to the eye has not been confirmed.
- Five fixes from PengVIn: card memory given back, steadier slow frames, real frames sent sooner, frame generation that comes back after a pause, and no launcher snow drawn behind the title.

**The mod "Aim, shadows and trees"** ([details, costs and origins](mods/aim-shadows-trees/README.md), [source](mod-source/aim-shadows-trees))

- Less stutter when taking aim, smooth fence and palm shadows, softer tree transitions, and finer textures and models.

**The settings** in `config.toml`

- FSR 4 in Quality, XeSS 2x frame generation, a limit of 120 FPS and the lighter RDNA 2 shaders.
- Sharpness at 0.7, sharper flat pictures far away, no motion blur and no heat haze.

Two bundled mods, Villain Wear and Spotify Radio, are left out.

## Settings you may want to change

| Under `[display]` in `config.toml` | For |
|---|---|
| `hdr = true` | An HDR screen |
| `output = "1920x1080"` | A fixed size instead of the screen's |
| `tree_lod_distance = 2` | More detail in far trees, for about 2% fewer FPS and more slow frames |

## Performance

RX 6900 XT, Ryzen 9 5900X, 3440x1440, XeSS 2x, HDR on. Compare figures only within one table.

**Against the original program**, same settings on both sides:

| | Original | This fork |
|---|---|---|
| Rendered FPS, Rush hour | 45.6 to 46.5 (4 runs) | 45.7, 46.5 (r2) |
| 1% low, Rush hour | 32.4 to 33.8 | 33.6, 34.3 (r2) |
| Frames slower than 33 ms when taking aim | 15 of 3,469 | **2 of 3,500** (the mod, on WingVIn 0.1.17) |

- Average speed is the same. The gains are less stutter when aiming and, since r5, a sharper picture far away.
- The original also draws the launcher's snow behind the title, which cost about 5% in one run. This fork stops it.
- r5 has not been run directly against the original. It costs about 2% against r4:

| 30 seconds through the city, mods off | Rendered FPS | 1% low |
|---|---|---|
| **r5 (latest)** | **44.7, 44.0** | **29.5, 28.3** |
| r4 | 45.3, 45.1 | 30.5, 29.5 |

Generated frames come on top. All measurements are in [BENCHMARKS.md](BENCHMARKS.md).

**Known problem:** WingVIn 0.1.22 can freeze for about 5 seconds and then go on, with the original program as well. It is not fixed yet, see [Stability](BENCHMARKS.md#stability).

If something else goes wrong, try the original program from [release `v0.1.22`](../../releases/tag/v0.1.22) before you report it to WingVIn.

## Contributors

1. [Jarvis-69](https://github.com/Jarvis-69): owner of this fork, settings and play testing
2. Claude (Anthropic): port of the mod and the fixes, sharper picture far away, benchmarks and documentation

## License

GPL-3.0-or-later, like WingVIn: see [LICENSE.txt](LICENSE.txt) and [CREDITS.txt](CREDITS.txt). The program is built from commit `fbc70cfd` of the [original source](https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git) with the patches in [engine-source](engine-source). The libraries in `deps` keep their own licenses.

This fork is not affiliated with the publisher of the title.
