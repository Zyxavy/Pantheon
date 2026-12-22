#requires -Version 5.1
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('Hermes')] [string] $Device = 'Hermes',
    [switch] $Audit,
    [switch] $Minimal,
    [switch] $Full,
    [switch] $DesktopOnly,
    [string] $WallpaperDirectory = "$HOME\Pictures\wallpapers",
    [ValidateSet('Android','Pan','Desktop','Skills')] [string[]] $Include = @()
)
$ErrorActionPreference = 'Stop'
if ($Minimal -and $Full) { throw 'Choose either -Minimal or -Full.' }
if ($DesktopOnly -and ($Minimal -or $Full -or $Include.Count)) { throw 'Use -DesktopOnly on its own.' }
$inspect = $Audit -or $WhatIfPreference
$base = Join-Path $PSScriptRoot 'devices\hermes'
$profileData = Get-Content -Raw -LiteralPath "$base\profile.json" | ConvertFrom-Json
$desktop = !$Minimal -or $Include -contains 'Desktop'
$android = $Full -or $Include -contains 'Android'
$pan = $Full -or $Include -contains 'Pan'
$packages = @()
if (!$Minimal -and !$DesktopOnly) { $packages += $profileData.windows }
if ($desktop) { $packages += $profileData.desktop }

function Install-Template($source, $target, $content = $null) {
    $name = Split-Path -Leaf $target
    if (Test-Path -LiteralPath $target) {
        if ($null -ne $content) { $same = [IO.File]::ReadAllText($target) -ceq $content }
        else { $same = (Get-FileHash -LiteralPath $source).Hash -eq (Get-FileHash -LiteralPath $target).Hash }
        if ($same) { Write-Host "[ok] $name" }
        else { Write-Host "[keep] $name differs, review manually" }
    } elseif ($inspect) { Write-Host "[create] $name" }
    else {
        [IO.Directory]::CreateDirectory((Split-Path -Parent $target)) | Out-Null
        if ($null -eq $content) { [IO.File]::Copy($source, $target, $false) }
        else {
            $stream = [IO.File]::Open($target, 'CreateNew', 'Write', 'None')
            try {
                $bytes = [Text.Encoding]::UTF8.GetBytes($content)
                $stream.Write($bytes, 0, $bytes.Length)
            } finally { $stream.Dispose() }
        }
        Write-Host "[created] $name"
    }
}

$drive = Get-PSDrive -Name ($env:LOCALAPPDATA.Substring(0,1))
$free = [math]::Floor($drive.Free / 1GB)
Write-Host "Windows free space: $free GiB"
if ($free -lt $profileData.reserveGiB) { Write-Warning 'Below the Hermes storage reserve.' }
if (!$inspect -and !$PSCmdlet.ShouldProcess('Hermes', 'Install selected modules and add missing configuration')) { return }
if (!$DesktopOnly) {
    Install-Template "$base\wslconfig" "$HOME\.wslconfig"
    foreach ($folder in 'Incoming','Outgoing') {
        $path = "$HOME\Shared\$folder"
        if (!(Test-Path -LiteralPath $path -PathType Container)) {
            if ($inspect) { Write-Host "[create] Shared\$folder" }
            else { [IO.Directory]::CreateDirectory($path) | Out-Null }
        }
    }
}
if ($desktop) {
    $yasb = if ($env:YASB_CONFIG_HOME) { $env:YASB_CONFIG_HOME } else { "$HOME\.config\yasb" }
    $komo = if ($env:KOMOREBI_CONFIG_HOME) { $env:KOMOREBI_CONFIG_HOME } else { $HOME }
    $whkd = if ($env:WHKD_CONFIG_HOME) { $env:WHKD_CONFIG_HOME } else { "$HOME\.config" }
    if ($WallpaperDirectory -notmatch '^[A-Za-z]:[\\/]' -or $WallpaperDirectory -match '[\r\n]') {
        throw 'Choose a local, absolute Windows wallpaper directory.'
    }
    $WallpaperDirectory = [IO.Path]::GetFullPath($WallpaperDirectory)
    if (!$inspect) { [IO.Directory]::CreateDirectory($WallpaperDirectory) | Out-Null }
    $wallpapers = @(
        'ascent.png', 'capsule.png', 'crossing.jpg', 'folds.png',
        'gaze.jpg', 'marble.jpg', 'mesh.png', 'orbit.png',
        'portrait.png', 'relief.png', 'saturn.jpg', 'skyline.webp',
        'still-life.jpg', 'transit.png', 'veil.jpg', 'voyager.jpg'
    )
    foreach ($image in $wallpapers) {
        Install-Template "$base\desktop\wallpapers\$image" (Join-Path $WallpaperDirectory $image)
    }
    $template = "$base\desktop\config.yaml"
    $bar = [IO.File]::ReadAllText($template).Replace('%USERPROFILE%\Pictures\wallpapers', $WallpaperDirectory.Replace("'", "''"))
    Install-Template $template (Join-Path $yasb 'config.yaml') $bar
    Install-Template "$base\desktop\styles.css" (Join-Path $yasb 'styles.css')
    Install-Template "$base\desktop\komorebi.json" (Join-Path $komo 'komorebi.json')
    Install-Template "$base\desktop\whkdrc" (Join-Path $whkd 'whkdrc')
}

$distros = @()
if (!$DesktopOnly -and (Get-Command wsl.exe -ErrorAction SilentlyContinue)) {
    $distros = @(wsl.exe --list --quiet 2>$null | ForEach-Object { ($_ -replace '\x00','').Trim() })
}
if (!$DesktopOnly -and $distros -notcontains 'Debian') {
    if ($inspect) { Write-Host '[missing] Debian on WSL 2' }
    else {
        Write-Host 'Install Debian. Restart if requested, open Debian, create your Linux user, then rerun this command.'
        wsl.exe --install -d Debian
        if ($LASTEXITCODE -notin 0,3010) { throw 'WSL installation failed. Check administrator access and virtualization.' }
        return
    }
}
foreach ($id in $packages) {
    if ($inspect) { Write-Host "[selected] $id"; continue }
    winget.exe list --id $id --exact --source winget --accept-source-agreements | Out-Null
    if ($LASTEXITCODE -eq 0) { Write-Host "[ok] $id"; continue }
    winget.exe install --id $id --exact --source winget --no-upgrade --accept-source-agreements
    if ($LASTEXITCODE -ne 0) { throw "WinGet failed for $id. Check App Installer and rerun." }
}
if ($desktop -and $inspect) {
    foreach ($cmd in 'yasbc','komorebic','whkd') {
        if (Get-Command $cmd -ErrorAction SilentlyContinue) { Write-Host "[ok] $cmd" }
        else { Write-Host "[missing from PATH] $cmd" }
    }
}
if ($distros -notcontains 'Debian') { return }
# Support both a Windows checkout and a Debian checkout opened through the WSL share.
if ($PSScriptRoot -match '^\\\\wsl(?:\$|\.localhost)\\Debian\\(.+)$') {
    $linuxRoot = '/' + $Matches[1].Replace('\','/')
} else {
    $linuxRoot = $PSScriptRoot
}
$flags = @()
if ($inspect) { $flags += '--audit' }
if ($Minimal) { $flags += '--minimal' }
if ($android) { $flags += '--android' }
if ($Full -or $Include -contains 'Skills') { $flags += '--skills' }
if ($pan) {
    $flags += '--pan'
    if ($inspect) {
        foreach ($part in 'runtime\b13576','models\Qwen3.5-4B-Q4_K_M.gguf','private\api.key') {
            if (!(Test-Path -LiteralPath "$env:LOCALAPPDATA\Pan\$part")) { Write-Host "[missing] Pan $part" }
        }
    } else {
        if ($free -lt 10) { throw 'Free at least 10 GiB before installing Pan.' }
        & "$PSScriptRoot\provisioning\pan.ps1"
    }
}
wsl.exe -d Debian --cd $linuxRoot --exec /bin/bash ./provisioning/debian.sh @flags
if ($LASTEXITCODE -ne 0) { throw 'Debian checks or installation failed. Resolve the message above and rerun.' }
if (!$inspect) { Write-Host 'Open a new terminal. See devices/hermes/recovery.md for desktop startup and sign-in.' }
