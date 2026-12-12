param(
    [string] $OutputDirectory = (Join-Path $PSScriptRoot 'bin'),
    [string] $TemporaryDirectory = (Join-Path $env:TEMP 'AsciiWallpaperRust-build'),
    [string] $Toolchain = '1.100.1-x86_64-pc-windows-gnu',
    [switch] $Native
)
$ErrorActionPreference = 'Stop'
Get-Command rustup,gcc,ar,windres -CommandType Application -ErrorAction Stop | Out-Null
$out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
$temp = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($TemporaryDirectory)
New-Item -ItemType Directory -Force -Path $out,$temp | Out-Null
$savedTarget = $env:CARGO_TARGET_DIR
$savedLib = $env:LIBRARY_PATH
$savedFlags = $env:RUSTFLAGS
$savedTemp = $env:TEMP
$savedTmp = $env:TMP
Push-Location -LiteralPath $PSScriptRoot
try {
    $env:CARGO_TARGET_DIR = Join-Path $temp 'target'
    $env:TEMP = $temp
    $env:TMP = $temp
    $lib = & rustup run $Toolchain rustc --print target-libdir --target x86_64-pc-windows-gnu
    if ($LASTEXITCODE -ne 0) { throw "Install the GNU toolchain first with rustup toolchain install $Toolchain --profile minimal" }
    # Rust provides GNU runtime libraries missing from some w64devkit installations.
    $runtime = Join-Path $lib 'self-contained'
    $env:LIBRARY_PATH = if ($savedLib) { "$runtime;$savedLib" } else { $runtime }
    if ($Native) { $env:RUSTFLAGS = "$savedFlags -C target-cpu=native".Trim() }
    & rustup run $Toolchain cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust release build failed.' }
    Copy-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-gnu\release\AsciiWallpaperRust.exe') -Destination $out
    Write-Output (Join-Path $out 'AsciiWallpaperRust.exe')
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR = $savedTarget
    $env:LIBRARY_PATH = $savedLib
    $env:RUSTFLAGS = $savedFlags
    $env:TEMP = $savedTemp
    $env:TMP = $savedTmp
}
