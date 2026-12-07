# Build and package Gia Lô locally on Windows (Portable .exe + Inno Setup .exe)
# without mutating tracked packaging templates (which keep the 0.0.0 sentinel).
param([string]$FfmpegPath)

$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir
try {
    $MetaJson = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    $Pkg = $MetaJson.packages | Where-Object { $_.name -eq "hz" } | Select-Object -First 1
    $Ver = $Pkg.version
    if (-not $Ver) {
        throw "Could not resolve hz version from Cargo.toml"
    }

    Write-Host "=== Building Gia Lô v$Ver ==="
    cargo build --release --locked --bin hz
    if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed." }

    New-Item -ItemType Directory -Force -Path dist | Out-Null
    $PortableOut = "dist\hz-$Ver-portable-windows-x86_64.exe"
    Copy-Item "target\release\hz.exe" $PortableOut -Force
    Write-Host "=== Built $PortableOut ==="

    $Compiler = (Get-Command iscc.exe -ErrorAction SilentlyContinue).Source
    if (-not $Compiler -and ${env:ProgramFiles(x86)}) {
        $InstalledCompiler = Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"
        if (Test-Path -LiteralPath $InstalledCompiler) { $Compiler = $InstalledCompiler }
    }
    if (-not $Compiler -and $env:LOCALAPPDATA) {
        $UserCompiler = Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"
        if (Test-Path -LiteralPath $UserCompiler) { $Compiler = $UserCompiler }
    }
    if (-not $Compiler) { throw "Inno Setup 6 (ISCC.exe) is required to build the installer." }

    $VsWhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path -LiteralPath $VsWhere)) {
        throw "Visual Studio or Build Tools with the MSVC x64 build tools is required to package the Visual C++ runtime."
    }
    $RuntimeDll = & $VsWhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 `
        -find 'VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT\vcruntime140.dll' |
        ForEach-Object { Get-Item -LiteralPath $_ } |
        Sort-Object { $_.VersionInfo.FileVersionRaw } -Descending | Select-Object -First 1
    if (-not $RuntimeDll) {
        throw "Could not locate the Visual Studio x64 redistributable CRT files."
    }

    $CompilerArgs = @("/DMyAppVersion=$Ver", "/DVCRuntimeDir=$($RuntimeDll.DirectoryName)")
    if ($FfmpegPath) { $CompilerArgs += "/DFfmpegPath=$(Resolve-Path -LiteralPath $FfmpegPath)" }
    $CompilerArgs += "packaging\windows\installer.iss"
    & $Compiler @CompilerArgs
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed." }

    # GitHub Releases and latest.json use stable ASCII asset filenames.
    $SetupOut = "dist\hz-$Ver-setup-windows-x86_64.exe"
    Move-Item -LiteralPath "dist\Gia Lô-Setup-v$Ver.exe" -Destination $SetupOut -Force
    Write-Host "=== Built $SetupOut ==="
} finally {
    Pop-Location
}
