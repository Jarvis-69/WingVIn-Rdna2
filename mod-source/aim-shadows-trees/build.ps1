# Tests and builds the mod, then puts the library in mods\aim-shadows-trees. Close the game first.
# Needs Rust 1.98 or later (MSVC). The tests that compare with the title read it from GTA_EXE; without it they are skipped.
$ErrorActionPreference = 'Stop'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$env:TEMP\mod-aim-shadows-trees" }
Push-Location $PSScriptRoot
try {
    cargo test --locked
    if ($LASTEXITCODE) { throw 'The tests failed: nothing was built.' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'The build failed.' }
    Copy-Item "$env:CARGO_TARGET_DIR\release\aim_shadows_trees.dll" "$PSScriptRoot\..\..\mods\aim-shadows-trees\" -Force
} finally { Pop-Location }
