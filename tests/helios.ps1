# Run in a fresh PowerShell process. Use disposable roots and mock WinGet.
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ("Helios test " + [guid]::NewGuid())
$scriptPath = Join-Path $PSScriptRoot '..\bootstrap.ps1'
$modelsScript = Join-Path $PSScriptRoot '..\provisioning\helios-models.ps1'
$androidScript = Join-Path $PSScriptRoot '..\provisioning\helios-android.ps1'

function winget.exe {
    if ($args[0] -ne 'list') { throw 'Unexpected installer call' }
    $global:LASTEXITCODE = 0
}

try {
    $env:YASB_CONFIG_HOME = "$root\yasb"
    $env:KOMOREBI_CONFIG_HOME = "$root\komorebi"
    $env:WHKD_CONFIG_HOME = "$root\shortcuts"

    & $scriptPath -Device Helios -DesktopOnly -WallpaperDirectory "$root\wallpapers" -WhatIf
    if (Test-Path $root) { throw 'Preview wrote files' }

    & $scriptPath -Device Helios -DesktopOnly -WallpaperDirectory "$root\wallpapers"
    foreach ($file in 'wallpapers\folds.png','wallpapers\transit.png','yasb\styles.css','yasb\config.yaml','komorebi\komorebi.json','shortcuts\whkdrc') {
        if (!(Test-Path "$root\$file" -PathType Leaf)) { throw "Missing $file" }
    }

    # Verify Helios desktop configs match Hermes templates identically.
    $hermesDesktop = Join-Path $PSScriptRoot '..\devices\hermes\desktop'
    foreach ($pair in @(
        @("$hermesDesktop\styles.css", "$root\yasb\styles.css"),
        @("$hermesDesktop\komorebi.json", "$root\komorebi\komorebi.json"),
        @("$hermesDesktop\whkdrc", "$root\shortcuts\whkdrc")
    )) {
        if ((Get-FileHash $pair[0]).Hash -ne (Get-FileHash $pair[1]).Hash) {
            throw "Desktop template mismatch for $(Split-Path -Leaf $pair[0])"
        }
    }
    $expectedBar = [IO.File]::ReadAllText("$hermesDesktop\config.yaml").Replace('%USERPROFILE%\Pictures\wallpapers', "$root\wallpapers".Replace("'", "''"))
    if ([IO.File]::ReadAllText("$root\yasb\config.yaml") -cne $expectedBar) {
        throw 'YASB config.yaml does not match Hermes template'
    }

    $images = Get-ChildItem "$root\wallpapers" -File
    if ($images.Count -ne 16) { throw 'Incomplete wallpaper collection' }
    foreach ($image in $images) {
        $source = Join-Path $hermesDesktop "wallpapers\$($image.Name)"
        if ((Get-FileHash $source).Hash -ne (Get-FileHash $image.FullName).Hash) { throw 'Wallpaper mismatch' }
    }

    # Verify existing customizations are preserved.
    Set-Content "$root\wallpapers\folds.png" 'existing'
    Set-Content "$root\yasb\styles.css" 'custom'
    & $scriptPath -Device Helios -DesktopOnly -WallpaperDirectory "$root\wallpapers"
    if ((Get-Content "$root\yasb\styles.css") -ne 'custom') { throw 'Overwrote custom style' }
    if ((Get-Content "$root\wallpapers\folds.png") -ne 'existing') { throw 'Overwrote wallpaper' }

    # Verify -Audit against disposable data/model/SDK roots writes nothing.
    $auditRoot = "$root\audit-only"
    & $scriptPath -Device Helios -Minimal -Audit -DataRoot "$auditRoot\data" -ModelRoot "$auditRoot\models"
    if (Test-Path $auditRoot) { throw 'Minimal audit wrote files' }

    & $modelsScript -ModelRoot "$auditRoot\models" -SkillsRoot "$auditRoot\skills" -Audit
    if (Test-Path $auditRoot) { throw 'Models audit wrote files' }

    & $androidScript -SdkRoot "$auditRoot\sdk" -FlutterRoot "$auditRoot\flutter" -InstallAndroid -InstallFlutter -Audit
    if (Test-Path $auditRoot) { throw 'Android/Flutter audit wrote files' }

    # Verify invalid cross-device flags fail fast.
    $threw = $false
    try { & $scriptPath -Device Helios -Include Pan -Audit } catch { $threw = $true }
    if (-not $threw) { throw 'Expected -Device Helios -Include Pan to fail' }

    $threw = $false
    try { & $scriptPath -Device Hermes -Include Models -Audit } catch { $threw = $true }
    if (-not $threw) { throw 'Expected -Device Hermes -Include Models to fail' }

    Write-Host 'Helios recovery checks passed'
} finally {
    if (Test-Path $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
