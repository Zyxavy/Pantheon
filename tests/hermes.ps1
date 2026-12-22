# Run in a fresh PowerShell process. Use disposable config roots and mock WinGet.
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ("Hermes test " + [guid]::NewGuid())
$scriptPath = Join-Path $PSScriptRoot '..\bootstrap.ps1'
function winget.exe {
    if ($args[0] -ne 'list') { throw 'Unexpected installer call' }
    $global:LASTEXITCODE = 0
}
try {
    $env:YASB_CONFIG_HOME = "$root\yasb"
    $env:KOMOREBI_CONFIG_HOME = "$root\komorebi"
    $env:WHKD_CONFIG_HOME = "$root\shortcuts"
    & $scriptPath -DesktopOnly -WallpaperDirectory "$root\wallpapers" -WhatIf
    if (Test-Path $root) { throw 'Preview wrote files' }
    & $scriptPath -DesktopOnly -WallpaperDirectory "$root\wallpapers"
    foreach ($file in 'wallpapers\folds.png','wallpapers\transit.png','yasb\styles.css','yasb\config.yaml','komorebi\komorebi.json','shortcuts\whkdrc') {
        if (!(Test-Path "$root\$file" -PathType Leaf)) { throw "Missing $file" }
    }
    $images = Get-ChildItem "$root\wallpapers" -File
    if ($images.Count -ne 16) { throw 'Incomplete wallpaper collection' }
    foreach ($image in $images) {
        $source = Join-Path $PSScriptRoot "..\devices\hermes\desktop\wallpapers\$($image.Name)"
        if ((Get-FileHash $source).Hash -ne (Get-FileHash $image.FullName).Hash) { throw 'Wallpaper mismatch' }
    }
    if (![IO.File]::ReadAllText("$root\yasb\config.yaml").Contains("$root\wallpapers")) { throw 'Missing wallpaper folder' }
    Set-Content "$root\wallpapers\folds.png" 'existing'
    Set-Content "$root\yasb\styles.css" 'custom'
    & $scriptPath -DesktopOnly -WallpaperDirectory "$root\wallpapers"
    if ((Get-Content "$root\yasb\styles.css") -ne 'custom') { throw 'Overwrote custom style' }
    if ((Get-Content "$root\wallpapers\folds.png") -ne 'existing') { throw 'Overwrote wallpaper' }
    Write-Host 'Hermes desktop checks passed'
} finally {
    if (Test-Path $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
