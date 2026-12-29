# Local Windows x64 package. Uses the normal Rust MSVC toolchain and Windows SDK.
[CmdletBinding()]
param([switch]$SmokeTest)

$ErrorActionPreference = 'Stop'
$native = Split-Path -Parent $PSScriptRoot
$root = Split-Path -Parent $native
$target = 'x86_64-pc-windows-msvc'
$targetDir = Join-Path $native 'target'
Push-Location $native
try {
    & cargo build --release --locked --target $target --target-dir $targetDir --features desktop-windows --bin windows
    if ($LASTEXITCODE -ne 0) { throw "Cargo failed with exit code $LASTEXITCODE" }

    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
    $out = Join-Path $targetDir "AnimalCursor-windows-x64-$stamp"
    New-Item -ItemType Directory -Path $out | Out-Null
    $exe = Join-Path $out 'AnimalCursor.exe'
    Copy-Item -LiteralPath (Join-Path $targetDir "$target\release\windows.exe") -Destination $exe
    foreach ($asset in 'sprites.html', 'index.html', 'flat.js', 'meadow.js', 'pets.js') {
        Copy-Item -LiteralPath (Join-Path $root $asset) -Destination $out
    }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'README.md') -Destination $out
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE.md') -Destination $out
    if ($SmokeTest) {
        $probe = Start-Process -FilePath $exe -ArgumentList '--smoke-test' -Wait -PassThru
        if ($probe.ExitCode -ne 0) { throw "Windows smoke test failed with exit code $($probe.ExitCode)" }
        Write-Output 'Passed hidden GPU, layered window and parking checks.'
    }
    Compress-Archive -LiteralPath $out -DestinationPath "$out.zip"
    Write-Output "Local package at $out.zip"
} finally {
    Pop-Location
}
