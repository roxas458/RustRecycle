$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'target\x86_64-pc-windows-msvc\release\rustrecycle.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build the Windows x64 executable manually first.' }
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Compress-Archive -LiteralPath @($exe,(Join-Path $root 'LICENSE'),(Join-Path $root 'README.md')) -DestinationPath (Join-Path $dist 'RustRecycle-0.1.1-Portable-x64.zip') -Force
