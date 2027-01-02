# Aim, shadows and trees

Six fixes taken from other ports, for title 1.0.2.1 and WingVIn.

**Switched off in this repository since `v0.1.23-r6`.** With finer models at 2x and real buildings at 1.5x it cost about 4% of the frame rate, and hardly showed on still pictures. To use it, switch it on in the launcher's Mods page, or write `aim-shadows-trees = true` in `mods\.pengvin\state.toml`. The change takes effect at the next start.

- **Smooth aiming**: when you take aim, the title asks for the whole scene in finer detail at once, then loads the old one again when you let go. It now keeps the level of detail from before. Through a scope, far objects may be simpler.
- **Fence and palm shadows**: they stay smooth while the camera moves, instead of breaking up into dots.
- **Smoother tree transitions**: a far tree turns into its detailed model over 10 metres instead of 5. A few more trees are drawn during the change.
- **Textures for the size shown**: with an upscaler, the title loads textures for the smaller picture the upscaler starts from. They are now loaded for the size of the screen: 1.5 times as fine in Quality, 2 in Performance, no change at native size. This can take more card memory; as the card fills up the extra is taken back, before Windows has to move anything out of it. Measured on an RX 6900 XT at 3440x1440 in Quality: small writing and worn surfaces are sharper where the title has finer levels to load, for 0.4 % of the frame rate.
- **Finer models farther out** (new in 1.2.0): the title picks the model of a thing by its distance alone. 1440 lines show the same models at the same distance as 1080, each a third larger in pixels. People, vehicles, props and plants now keep their finer models farther out. A second setting does the same for buildings, which have plain stand-ins from some way off. Nothing is drawn farther out than before.
- **Finer textures at speed** (new in 1.2.0): above 100 km/h, the title gives the small things you pass their coarsest textures only, and keeps the finest from the large ones. They now get finer ones as long as the card has room.

## Settings

Pause menu → WingVIn → Mods, or the launcher's Mods page once the title has been started with this mod.

The first four are switches, all on by default. A change takes effect at the next start. The others can be changed while playing:

| Setting | Choices | Default |
|---|---|---|
| Finer models reach | As in the game, For your screen (1.33x on 1440 lines, 2x on 2160), 1.5x, 2x | For your screen |
| Real buildings reach | As in the game, 1.5x, 2x, 3x | As in the game |
| Finer textures at speed | On, Off | On |

## What the new ones cost

RX 6900 XT, 3440x1440, FSR 4 Quality, no generated frames. Average of four still views in daylight: a street, a beach, a road and a field.

| | Rendered FPS |
|---|---|
| Finer models for a screen of 1440 lines | −0.5 %, within the margin of error |
| Finer models 2x | −1.8 % |
| Finer models 2x, real buildings 2x | −4.0 % |

The first is hard to see. At 2x, thin parts and bushes keep their shape farther out. Far trees are not this mod's: WingVIn has its own setting for them, Tree Detail Distance, and that one shows the most.

Finer textures at speed has been checked against the title's code, but neither measured nor compared in the game yet.

## If nothing changes

The mod's log (`mods\.pengvin\logs\aim-shadows-trees.log`) says for each fix whether it is in place, how fine the textures are wanted and how far out the finer models reach. After an update of the title or of WingVIn, a fix that no longer recognises the code it changes leaves it alone and says so in that log.

## Origin and license

Aiming: PengVIn (d6752affc). Shadows: MandyFR/mandy (8f69786b, 4f7986dd). Trees: recompdev/tequila (ab869c2b5, Marc Mas). Textures: recompdev/tequila (6c821b9a6), after LarpSandwich Native by MochaMishu. Models and buildings: LarpSandwich Native (c7ed371), by way of recompdev/tequila (de20e6829). Textures at speed: LarpSandwich Native (c7ed371), which has it from Vodka 0.9.2. License GPL-3.0-or-later; the mod interface (`pengvin-mod`) is under the MIT license.
