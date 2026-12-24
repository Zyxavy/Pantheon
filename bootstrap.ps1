#requires -Version 5.1
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('Hermes','Helios','Atlas')] [string] $Device = 'Hermes',
    [switch] $Audit,
    [switch] $Minimal,
    [switch] $Full,
    [switch] $DesktopOnly,
    [string] $WallpaperDirectory = "$HOME\Pictures\wallpapers",
    [string] $DataRoot = '',
    [string] $ModelRoot = '',
    [ValidateSet('Android','Pan','Models','Flutter','Utilities','Desktop','Skills')] [string[]] $Include = @()
)
$ErrorActionPreference = 'Stop'
if ($Minimal -and $Full) { throw 'Choose either -Minimal or -Full.' }
if ($DesktopOnly -and ($Minimal -or $Full -or $Include.Count)) { throw 'Use -DesktopOnly on its own.' }
if ($Device -eq 'Hermes') {
    foreach ($opt in 'Models','Flutter','Utilities') {
        if ($Include -contains $opt) { throw "-Include $opt is not supported on Hermes." }
    }
} elseif ($Device -eq 'Atlas') {
    foreach ($opt in 'Pan','Android','Flutter') {
        if ($Include -contains $opt) { throw "-Include $opt is not supported on Atlas." }
    }
} else {
    if ($Include -contains 'Pan') { throw '-Include Pan is for Hermes only. Use -Include Models on Helios.' }
}

$inspect = $Audit -or $WhatIfPreference
$base = Join-Path $PSScriptRoot ("devices\" + $Device.ToLowerInvariant())
$desktopBase = Join-Path $PSScriptRoot 'devices\hermes\desktop'
$deviceDesktop = Join-Path $base 'desktop'
$desktopConfigBase = if (Test-Path -LiteralPath (Join-Path $deviceDesktop 'config.yaml') -PathType Leaf) { $deviceDesktop } else { $desktopBase }
$profileData = Get-Content -Raw -LiteralPath "$base\profile.json" | ConvertFrom-Json
$desktop = !$Minimal -or $Include -contains 'Desktop'
$android = ($Device -ne 'Atlas') -and ($Full -or $Include -contains 'Android')
$skills = $Full -or $Include -contains 'Skills'
$pan = ($Device -eq 'Hermes') -and ($Full -or $Include -contains 'Pan')
$models = ($Device -in 'Helios','Atlas') -and ($Full -or $Include -contains 'Models')
$flutter = ($Device -eq 'Helios') -and ($Full -or $Include -contains 'Flutter')
$utilities = ($Device -in 'Helios','Atlas') -and ($Full -or $Include -contains 'Utilities')

$packages = @()
if ($Device -eq 'Hermes') {
    if (!$Minimal -and !$DesktopOnly) { $packages += $profileData.windows }
    if ($desktop) { $packages += $profileData.desktop }
} else {
    if (!$DesktopOnly) { $packages += $profileData.minimal }
    if (!$Minimal -and !$DesktopOnly) { $packages += $profileData.windows }
    if ($desktop) { $packages += $profileData.desktop }
    if ($utilities) { $packages += $profileData.utilities }
    if ($android) { $packages += $profileData.android }
}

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

function Set-UserEnvVar([string] $name, [string] $value) {
    $current = [Environment]::GetEnvironmentVariable($name, 'User')
    if ($current -eq $value) { Write-Host "[ok] $name=$value" }
    elseif ($inspect) { Write-Host "[set env] $name=$value" }
    else {
        [Environment]::SetEnvironmentVariable($name, $value, 'User')
        Write-Host "[set] $name=$value"
    }
}

function Assert-AbsoluteWindowsPath([string] $path, [string] $label) {
    if ($path -notmatch '^[A-Za-z]:[\\/]' -or $path -match '[\r\n]') {
        throw "Choose a local, absolute Windows path for $label."
    }
    return [IO.Path]::GetFullPath($path)
}

$sysDriveName = $env:LOCALAPPDATA.Substring(0, 1)
$drive = Get-PSDrive -Name $sysDriveName
$free = [math]::Floor($drive.Free / 1GB)
Write-Host "Windows ($($sysDriveName):) free space: $free GiB"
if ($free -lt $profileData.reserveGiB) { Write-Warning "Below the $Device storage reserve." }

if ($Device -in 'Helios','Atlas') {
    if ([string]::IsNullOrWhiteSpace($DataRoot)) {
        $defaultDrive = "$($profileData.defaultDataDrive):\"
        if (Test-Path -LiteralPath $defaultDrive) { $DataRoot = $defaultDrive }
        else { $DataRoot = $HOME }
    }
    $DataRoot = Assert-AbsoluteWindowsPath $DataRoot '-DataRoot'
    if ([string]::IsNullOrWhiteSpace($ModelRoot)) {
        $ModelRoot = Join-Path $DataRoot 'Models'
    }
    $ModelRoot = Assert-AbsoluteWindowsPath $ModelRoot '-ModelRoot'

    $dataDriveName = $DataRoot.Substring(0, 1)
    $dataReserve = if ($profileData.PSObject.Properties['dataReserveGiB']) { $profileData.dataReserveGiB } else { $profileData.reserveGiB }
    if ($dataDriveName -ne $sysDriveName) {
        $dataDrive = Get-PSDrive -Name $dataDriveName -ErrorAction SilentlyContinue
        if ($dataDrive) {
            $dataFree = [math]::Floor($dataDrive.Free / 1GB)
            Write-Host "Data ($($dataDriveName):) free space: $dataFree GiB"
            if ($dataFree -lt $dataReserve) { Write-Warning "Below the $Device data drive reserve." }
        }
    } else {
        $dataFree = $free
    }
}

if (!$inspect -and !$PSCmdlet.ShouldProcess($Device, 'Install selected modules and add missing configuration')) { return }

if ($Device -eq 'Hermes' -and !$DesktopOnly) {
    Install-Template "$base\wslconfig" "$HOME\.wslconfig"
    foreach ($folder in 'Incoming','Outgoing') {
        $path = "$HOME\Shared\$folder"
        if (!(Test-Path -LiteralPath $path -PathType Container)) {
            if ($inspect) { Write-Host "[create] Shared\$folder" }
            else { [IO.Directory]::CreateDirectory($path) | Out-Null }
        }
    }
}

if ($Device -in 'Helios','Atlas' -and !$DesktopOnly) {
    $dataFolders = if ($Device -eq 'Helios') { @('Projects','dev','.pip-cache','.uv-cache','.npm-cache') } else { @('Projects','.pip-cache','.uv-cache','.npm-cache') }
    foreach ($folder in $dataFolders) {
        $path = Join-Path $DataRoot $folder
        if (!(Test-Path -LiteralPath $path -PathType Container)) {
            if ($inspect) { Write-Host "[create] $path" }
            else { [IO.Directory]::CreateDirectory($path) | Out-Null; Write-Host "[created] $path" }
        } else {
            Write-Host "[ok] $path"
        }
    }
    Set-UserEnvVar 'PIP_CACHE_DIR' (Join-Path $DataRoot '.pip-cache')
    Set-UserEnvVar 'UV_CACHE_DIR' (Join-Path $DataRoot '.uv-cache')
}

if ($desktop) {
    $yasb = if ($env:YASB_CONFIG_HOME) { $env:YASB_CONFIG_HOME } else { "$HOME\.config\yasb" }
    $komo = if ($env:KOMOREBI_CONFIG_HOME) { $env:KOMOREBI_CONFIG_HOME } else { $HOME }
    $whkd = if ($env:WHKD_CONFIG_HOME) { $env:WHKD_CONFIG_HOME } else { "$HOME\.config" }
    $WallpaperDirectory = Assert-AbsoluteWindowsPath $WallpaperDirectory '-WallpaperDirectory'
    if (!$inspect) { [IO.Directory]::CreateDirectory($WallpaperDirectory) | Out-Null }
    $deviceWallpapers = Join-Path $deviceDesktop 'wallpapers'
    if (Test-Path -LiteralPath $deviceWallpapers -PathType Container) {
        $wallpaperSource = $deviceWallpapers
        $wallpapers = @(Get-ChildItem -LiteralPath $deviceWallpapers -File |
            Where-Object { $_.Extension -match '^\.(png|jpg|jpeg|webp)$' } |
            Sort-Object Name |
            Select-Object -ExpandProperty Name)
    } else {
        $wallpaperSource = Join-Path $desktopBase 'wallpapers'
        $wallpapers = @(
            'ascent.png', 'capsule.png', 'crossing.jpg', 'folds.png',
            'gaze.jpg', 'marble.jpg', 'mesh.png', 'orbit.png',
            'portrait.png', 'relief.png', 'saturn.jpg', 'skyline.webp',
            'still-life.jpg', 'transit.png', 'veil.jpg', 'voyager.jpg'
        )
    }
    foreach ($image in $wallpapers) {
        Install-Template (Join-Path $wallpaperSource $image) (Join-Path $WallpaperDirectory $image)
    }
    $template = "$desktopConfigBase\config.yaml"
    $bar = [IO.File]::ReadAllText($template).Replace('%USERPROFILE%\Pictures\wallpapers', $WallpaperDirectory.Replace("'", "''"))
    Install-Template $template (Join-Path $yasb 'config.yaml') $bar
    Install-Template "$desktopConfigBase\styles.css" (Join-Path $yasb 'styles.css')
    Install-Template "$desktopConfigBase\komorebi.json" (Join-Path $komo 'komorebi.json')
    Install-Template "$desktopConfigBase\whkdrc" (Join-Path $whkd 'whkdrc')
}

$distros = @()
if ($Device -eq 'Hermes' -and !$DesktopOnly -and (Get-Command wsl.exe -ErrorAction SilentlyContinue)) {
    $distros = @(wsl.exe --list --quiet 2>$null | ForEach-Object { ($_ -replace '\x00','').Trim() })
}
if ($Device -eq 'Hermes' -and !$DesktopOnly -and $distros -notcontains 'Debian') {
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

if ($Device -in 'Helios','Atlas') {
    $recoveryDoc = "devices/$($Device.ToLowerInvariant())/recovery.md"
    if ($DesktopOnly) {
        if (!$inspect) { Write-Host "Open a new terminal. See $recoveryDoc for desktop startup." }
        return
    }
    if (!$Minimal) {
        $npmCache = Join-Path $DataRoot '.npm-cache'
        if (Get-Command npm -ErrorAction SilentlyContinue) {
            if ($inspect) {
                Write-Host "[check npm cache] $npmCache"
                foreach ($pkg in $profileData.npmGlobal) { Write-Host "[selected npm] $pkg" }
            } else {
                npm config set cache $npmCache --location=global | Out-Null
                foreach ($pkg in $profileData.npmGlobal) {
                    npm install -g $pkg
                    if ($LASTEXITCODE -ne 0) { throw "npm global install failed for $pkg." }
                }
            }
        } elseif ($inspect) {
            Write-Host '[missing from PATH] npm'
        }

        if ($profileData.PSObject.Properties['cargoTools'] -and $profileData.cargoTools.Count -gt 0) {
            if (Get-Command cargo -ErrorAction SilentlyContinue) {
                foreach ($crate in $profileData.cargoTools) {
                    if ($inspect) { Write-Host "[selected cargo] $crate" }
                    else {
                        $installed = cargo install --list 2>$null | Select-String -Pattern ("^" + [regex]::Escape($crate) + " ")
                        if ($installed) { Write-Host "[ok] cargo $crate" }
                        else {
                            cargo install $crate
                            if ($LASTEXITCODE -ne 0) { throw "cargo install failed for $crate." }
                        }
                    }
                }
            } elseif ($inspect) {
                Write-Host '[missing from PATH] cargo'
            }
        }

        if (Get-Command code -ErrorAction SilentlyContinue) {
            $existingExts = if ($inspect) { @() } else { @(code --list-extensions 2>$null) }
            foreach ($ext in $profileData.vscodeExtensions) {
                if ($inspect) { Write-Host "[selected vscode] $ext" }
                elseif ($existingExts -contains $ext) { Write-Host "[ok] vscode $ext" }
                else {
                    code --install-extension $ext --force
                    if ($LASTEXITCODE -ne 0) { throw "VS Code extension install failed for $ext." }
                }
            }
        } elseif ($inspect) {
            Write-Host '[missing from PATH] code'
        }
    }

    if ($models) {
        if ($Device -eq 'Helios') {
            if (!$inspect -and $dataFree -lt 15) { throw 'Free at least 15 GiB on the data drive before installing Helios models.' }
            & "$PSScriptRoot\provisioning\helios-models.ps1" -ModelRoot $ModelRoot -RepoRoot $PSScriptRoot -Audit:$inspect
        } else {
            if (!$inspect -and $dataFree -lt 6) { throw 'Free at least 6 GiB on the data drive before installing Atlas models.' }
            & "$PSScriptRoot\provisioning\atlas-models.ps1" -ModelRoot $ModelRoot -RepoRoot $PSScriptRoot -Audit:$inspect
        }
    }
    if ($Device -eq 'Helios' -and ($android -or $flutter)) {
        & "$PSScriptRoot\provisioning\helios-android.ps1" `
            -SdkRoot (Join-Path $DataRoot 'dev\Android\Sdk') `
            -FlutterRoot (Join-Path $DataRoot 'dev\flutter') `
            -InstallAndroid:$android -InstallFlutter:$flutter -Audit:$inspect
    }
    if ($skills) {
        & "$PSScriptRoot\provisioning\skills.ps1" -Audit:$inspect
    }
    if (!$inspect) { Write-Host "Open a new terminal. See $recoveryDoc for desktop startup and sign-in." }
    return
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
if ($skills) { $flags += '--skills' }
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
