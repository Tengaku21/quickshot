$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    Write-Host "Building Quickshot (release)..." -ForegroundColor Cyan
    cargo build --release --workspace

    $iscc = Get-ChildItem -Path `
        "C:\Program Files\Inno Setup *\ISCC.exe", `
        "C:\Program Files (x86)\Inno Setup *\ISCC.exe", `
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup *\ISCC.exe") `
        -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending |
        Select-Object -ExpandProperty FullName -First 1

    if (-not $iscc) {
        $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
        if ($cmd) { $iscc = $cmd.Source }
    }
    if (-not $iscc) {
        throw "Could not find ISCC.exe. Make sure Inno Setup is installed or add ISCC.exe to PATH."
    }

    Write-Host "Compiling installer with $iscc..." -ForegroundColor Cyan
    & $iscc (Join-Path $PSScriptRoot "quickshot.iss")

    Write-Host "Done! Installer created in dist\" -ForegroundColor Green
} finally {
    Pop-Location
}
