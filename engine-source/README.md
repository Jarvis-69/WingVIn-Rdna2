# WingVIn 0.1.21 with four fixes from PengVIn

`WingVIn.exe` of this fork is built from WingVIn 0.1.21 (commit `602a0a24`) and `pengvin-fixes-for-0.1.21.patch`. The other program files are those of the official 0.1.21 package.

| Fix | From PengVIn | What it does |
|---|---|---|
| Released textures leave the card | commit `d0ee89f1`, its part in `textures.rs` | Memory of a texture the title has let go is given back even while the title sends an old command list again in every frame |
| Steady descriptor sampling | patch `0dde7f2f933a`, adapted | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered frames a second |
| Real frames reach the screen sooner | patch `8c9e9535fa63` | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two |
| Frame generation comes back | patch `6ec068915a6e` | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start |

## Building it again

Needs Rust 1.100.1, Visual Studio's C++ build tools with the Windows SDK, `clang-cl` (LLVM 23.1.7 was used) and glslang (16.7.0 was used, with `glslang.exe` copied to `glslangValidator.exe`), all in the PATH, and git.

```
git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git wingvin
cd wingvin
git checkout 602a0a24
git am path\to\engine-source\pengvin-fixes-for-0.1.21.patch
.\build-windows.ps1
```

The program is `target\x86_64-pc-windows-msvc\release\pengvin.exe`; copy it over `WingVIn.exe`. The mod in `mod-source` has its own `build.ps1`.

License: GPL-3.0-or-later, as WingVIn and PengVIn.
