# WingVIn 0.1.23 with four fixes from PengVIn, sharper far away, and less memory for ray tracing

`WingVIn.exe` of this fork is built from WingVIn 0.1.23 (commit `8c886d3b`) and the eleven patches in `patches`. The other program files are those of the official 0.1.23 package. The patches for 0.1.22 are in this repository's tag `v0.1.22-r5`.

Patches 0001 and 0002, from PengVIn:

| Fix | From PengVIn | What it does |
|---|---|---|
| Released textures leave the card | commit `d0ee89f1`, its part in `textures.rs` | Memory of a texture the title has let go is given back even while the title sends an old command list again in every frame |
| Steady descriptor sampling | patch `0dde7f2f933a`, adapted | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered frames a second |
| Real frames reach the screen sooner | patch `8c9e9535fa63` | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two. No gain was measured on top of what WingVIn does already |
| Frame generation comes back | patch `6ec068915a6e` | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start |

The fifth fix of r5, the launcher's snow, is gone: WingVIn 0.1.23 stops the snow by itself while the title runs.

Patches 0003 to 0011:

| Patch | What it does | Switches, under `[dev]` in `config.toml` |
|---|---|---|
| 0003 | A cable thinner than a pixel is drawn as thin as it is. It stays whole while the camera turns, and looks a little paler than in the original | `gpu.thin_cables` |
| 0004 | Sharp textures are loaded from farther off | `gpu.far_textures` |
| 0005 | Haze no longer replaces the picture by a smoothed one; distant ground and surfaces seen at a slant are read as sharply as the rest | `gpu.clear_haze`, `gpu.sharp_ground`, `gpu.sharp_slants` |
| 0006 | Sand, earth and lawns are painted as finely as they are shown | `gpu.fine_ground` |
| 0007 | Textures are not sharpened twice when a mod does it already | none |
| 0008 | The reach of 0004 comes back soon after a load, and while the card holds textures that are no longer shown | none of its own (`gpu.far_textures`) |
| 0009 | The reach of 0004 follows the room on the card in bytes, which 0.1.23 needs | none of its own (`gpu.far_textures`) |
| 0010 | New in r6: the ray tracing structures the title loads lie closer together, and on RDNA 2 each is compacted | `gpu.rt_fill_slabs`, `gpu.rt_compact_loaded` |
| 0011 | Compacting is done only where these structures are built on the same queue as the pictures. It is off while separate compute queues are in use, as with FSR frame generation | none of its own |

**Open question behind 0011.** During development, a test that ran without the title compacted very large structures on a separate compute queue, and hung an RX 6900 XT. The cause is not known. On the pictures' queue the same test passes: 900 structures went from 57,675 to 40,068 KiB, and 131,072 rays found the same before, during and after. To switch compacting off altogether, set `gpu.rt_compact_loaded = false` under `[dev]`.

The haze, the wind in the cables and part of the textures come from LarpSandwich Native.

The third piece of 0001 can be switched off for a test: set the environment variable `PENGVIN_TEST_REAL_PIECES=2` before the program starts.

## Building it again

Needs Rust 1.100.1, Visual Studio's C++ build tools with the Windows SDK, LLVM (`clang-cl`, `lld-link` and `llvm-profdata`; 23.1.7 was used) and glslang (16.7.0 was used, with `glslang.exe` copied to `glslangValidator.exe`), all in the PATH, and git.

The program is built twice. The first one records which parts of it the title uses, and the second one is made with that profile. Without the profile, 1% lows are lower: see the [benchmarks](../BENCHMARKS.md#how-the-program-is-built). The project's own `build-windows.ps1` builds without one.

In PowerShell:

```powershell
git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git wingvin
cd wingvin
git checkout 8c886d3b
git am (Get-ChildItem path\to\engine-source\patches\*.patch).FullName

$env:CC_x86_64_pc_windows_msvc = "clang-cl"
$env:CXX_x86_64_pc_windows_msvc = "clang-cl"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "lld-link"
$env:PENGVIN_RELEASE_SOURCE = "wingvin/source/program"

# 1. The program that records
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3 -Cprofile-generate=C:\build\profile"
$env:CARGO_TARGET_DIR = "C:\build\recording"
cargo build --release --locked --target x86_64-pc-windows-msvc -p pengvin
```

Copy `C:\build\recording\x86_64-pc-windows-msvc\release\pengvin.exe` over `WingVIn.exe` in a copy of this folder. In that copy, run these one after the other. Both close by themselves:

```powershell
.\WingVIn.exe benchmark --allow-fg
.\WingVIn.exe run --bench aim
```

Then, back in `wingvin` and in the same PowerShell window:

```powershell
# 2. The program itself
llvm-profdata merge -o C:\build\wingvin.profdata (Get-ChildItem C:\build\profile\*.profraw).FullName
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3 -Cprofile-use=C:\build\wingvin.profdata"
$env:CARGO_TARGET_DIR = "C:\build\program"
cargo build --release --locked --target x86_64-pc-windows-msvc -p pengvin
```

The program is `C:\build\program\x86_64-pc-windows-msvc\release\pengvin.exe`; copy it over `WingVIn.exe`.

For r6 the profile was recorded again, with a 30-second route through the city in place of the first command. The release also had `--remap-path-prefix`, and the name of one build folder that was left in the finished file was blanked afterwards: 87 bytes of text, which the program only uses to recognise its own source folder. The measured program and the released one differ in nothing else.

The mod in `mod-source` has its own `build.ps1`.

License: GPL-3.0-or-later, as WingVIn and PengVIn.
