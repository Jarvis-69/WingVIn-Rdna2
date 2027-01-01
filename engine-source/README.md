# Changes tested on WingVIn 0.1.22, and left out

**The program in this fork's release does not have these changes.** It is the original 0.1.22. `pengvin-changes-for-0.1.22.patch` is here for those who want to build it with them, on top of WingVIn's commit `fbc70cfd`.

They were left out because every program built here, even from the unchanged source, had lower 1% lows than the original. The figures are in the [main README](../README.md#why-the-four-fixes-are-gone).

| Change | From PengVIn | What it does |
|---|---|---|
| Released textures leave the card | commit `d0ee89f1`, its part in `textures.rs` | Memory of a texture the title has let go is given back even while the title sends an old command list again in every frame |
| Steady descriptor sampling | patch `0dde7f2f933a`, adapted | A slow frame no longer makes the next one do more of this work. Acts only below 32 rendered frames a second |
| Real frames reach the screen sooner | patch `8c9e9535fa63` | With 2x frame generation, the work a real frame waits behind is cut into three pieces instead of two. 0.1.22 also copies frames to the screen ahead of time, and no gain was measured on top of that |
| Frame generation comes back | patch `6ec068915a6e` | When the card is full for a moment, frame generation pauses for 30 frames instead of stopping until the next start |
| Faster memory copies and fills | patch `5285c433b278`, by toussoul | The title's `memcpy`, `memmove` and `memset` are answered by faster code, and two frequent simulation callbacks find their data in the cache. No gain was measured in Rush hour |

Two of them can be switched off without building again:

- The memory copies: `own_copies = false` under `[dev.gpu]` in `config.toml`.
- The third piece: the environment variable `PENGVIN_TEST_REAL_PIECES=2`, read when the program starts.

## Building it

Needs Rust 1.100.1, Visual Studio's C++ build tools with the Windows SDK, `clang-cl` (LLVM 23.1.7 was used) and glslang (16.7.0 was used, with `glslang.exe` copied to `glslangValidator.exe`), all in the PATH, and git.

```
git clone https://seed.radicle.garden/z3LpR11DDTA6XyYrPfBAXGt4DGCho.git wingvin
cd wingvin
git checkout fbc70cfd
git am path\to\engine-source\pengvin-changes-for-0.1.22.patch
.\build-windows.ps1
```

The program is `target\x86_64-pc-windows-msvc\release\pengvin.exe`; copy it over `WingVIn.exe`. The mod in `mod-source` has its own `build.ps1`.

License: GPL-3.0-or-later, as WingVIn and PengVIn.
