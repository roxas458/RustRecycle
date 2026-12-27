param([switch]$Remove, [string]$Executable)
$ErrorActionPreference = 'Stop'
# Add an explicit per-user desktop background menu, never override system verbs.
$key = 'HKCU:\Software\Classes\DesktopBackground\Shell\RustRecycle.Open'
if ($Remove) {
    if (Test-Path -LiteralPath $key) {
        $owner = (Get-ItemProperty -LiteralPath $key -Name RustRecycleOwner -ErrorAction SilentlyContinue).RustRecycleOwner
        if ($owner -ne 'RustRecycle') { throw 'Refusing to remove an unowned key.' }
        Remove-Item -LiteralPath $key -Recurse
    }
    return
}
if (!$Executable) { throw 'Specify -Executable with the path to rustrecycle.exe.' }
$exe = (Resolve-Path -LiteralPath $Executable).Path
if (!(Test-Path -LiteralPath $exe -PathType Leaf) -or [IO.Path]::GetFileName($exe) -ne 'rustrecycle.exe') { throw 'Invalid executable path.' }
if (Test-Path -LiteralPath $key) { throw 'Menu already exists; remove it first.' }
New-Item -Path $key -Force | Out-Null
New-ItemProperty -LiteralPath $key -Name RustRecycleOwner -Value RustRecycle | Out-Null
Set-Item -LiteralPath $key -Value 'Open RustRecycle'
New-ItemProperty -LiteralPath $key -Name Icon -Value "$exe,0" | Out-Null
New-Item -Path "$key\command" -Value ('"' + $exe + '"') | Out-Null
