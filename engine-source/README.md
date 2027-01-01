# WingVIn 0.1.22 with five fixes from PengVIn

`WingVIn.exe` of this fork is built from WingVIn 0.1.22 (commit `fbc70cfd`) and two patches: `pengvin-fixes-for-0.1.22.patch` (the first four fixes) and `launcher-snow.patch` (the fifth). The other program files are those of the official 0.1.22 package.

| Fix | From PengVIn | What it does |
|---|---|---|
| Released textures leave the card | commit `d0ee89f1`, its part in `textures.rs` | Memory of a texture the title has let go is given back even while the title sends an old command list again in every frame |
| Steady descriptor sampling | patch `0dde7f2f933a`, adapted | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered frames a second |
| Real frames reach the screen sooner | patch `8c9e9535fa63` | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two. 0.1.22 also copies frames to the screen ahead of time, and no gain was measured on top of that |
| Frame generation comes back | patch `6ec068915a6e` | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start |
| The launcher's snow stops | commit `9f5ee179f`, adapted | The snow of the Christmas theme is not drawn while the title runs. In WingVIn 0.1.22 only the clock of the lights stopped |

The third piece can be switched off for a test: set the environment variable `PENGVIN_TEST_REAL_PIECES=2` before the program starts.

Faster memory copies and fills by toussoul (PengVIn patch `5285c433b278`) were tested too. They are not in the program, because no gain was measured. They are in `engine-source` of this repository's tag `v0.1.22`.

## Building it again

Needs Rust 1.100.1, Visual Studio's C++ build tools with the Windows SDK, LLVM (`clang-cl`, `lld-link` and `llvm-profdata`; 23.1.7 was used) and glslang (16.7.0 was used, with `glslang.exe` copied to `glslangValidator.exe`), all in the PATH, and git.

The program is built twice. The first one records which parts of it the title uses, and the second one is made with that profile. Without the profile, 1% lows are lower: see the [main README](../README.md#how-the-program-is-built). The project's own `build-windows.ps1` builds without one.

In PowerShell:

```powershell
git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git wingvin
cd wingvin
git checkout fbc70cfd
git am path\to\engine-source\pengvin-fixes-for-0.1.22.patch
git am path\to\engine-source\launcher-snow.patch

$env:CC_x86_64_pc_windows_msvc = "clang-cl"
$env:CXX_x86_64_pc_windows_msvc = "clang-cl"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "lld-link"

# 1. The program that records
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3 -Cprofile-generate=C:\build\profile"
$env:CARGO_TARGET_DIR = "C:\build\recording"
cargo build --release --locked --target x86_64-pc-windows-msvc -p pengvin
```

Copy `C:\build\recording\x86_64-pc-windows-msvc\release\pengvin.exe` over `WingVIn.exe` in a copy of this folder. In that copy, run what was recorded for this release, one after the other. Both close by themselves:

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

The program is `C:\build\program\x86_64-pc-windows-msvc\release\pengvin.exe`; copy it over `WingVIn.exe`. The release also had `--remap-path-prefix`, which only takes the folders of the build PC out of the file.

Record again after a change to the engine: a change of 12 lines made the compiler drop the profile of 480 functions. `launcher-snow.patch` came after the recording, and the program of `v0.1.22-r3` uses the profile of `v0.1.22-r2`: the compiler dropped the profile of 18 more functions, all of them in the launcher's window.

The mod in `mod-source` has its own `build.ps1`.

License: GPL-3.0-or-later, as WingVIn and PengVIn.
