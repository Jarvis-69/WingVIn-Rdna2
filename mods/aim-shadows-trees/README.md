# Aim, shadows and trees

Four fixes taken from other ports, for title 1.0.2.1 and WingVIn.

- **Smooth aiming**: when you take aim, the title asks for the whole scene in finer detail at once, then loads the old one again when you let go. It now keeps the level of detail from before. Through a scope, far objects may be simpler.
- **Fence and palm shadows**: they stay smooth while the camera moves, instead of breaking up into dots.
- **Smoother tree transitions**: a far tree turns into its detailed model over 10 metres instead of 5. A few more trees are drawn during the change.
- **Textures for the size shown**: with an upscaler, the title loads textures for the smaller picture the upscaler starts from. They are now loaded for the size of the screen: 1.5 times as fine in Quality, 2 in Performance, no change at native size. This can take more card memory; as the card fills up the extra is taken back, before Windows has to move anything out of it. Measured on an RX 6900 XT at 3440x1440 in Quality: small writing and worn surfaces are sharper where the title has finer levels to load, for 0.4 % of the frame rate.

## Settings

Pause menu → WingVIn → Mods, or the launcher's Mods page once the title has been started with this mod: one switch for each fix, all four on by default. A change takes effect at the next start.

## If nothing changes

The mod's log (`mods\.pengvin\logs\aim-shadows-trees.log`) says for each fix whether it is in place, and how fine the textures are wanted. After an update of the title or of WingVIn, a fix that no longer recognises the code it changes leaves it alone and says so in that log.

## Origin and license

Aiming: PengVIn (d6752affc). Shadows: MandyFR/mandy (8f69786b, 4f7986dd). Trees: recompdev/tequila (ab869c2b5, Marc Mas). Textures: recompdev/tequila (6c821b9a6), after LarpSandwich Native by MochaMishu. License GPL-3.0-or-later; the mod interface (`pengvin-mod`) is under the MIT license.
