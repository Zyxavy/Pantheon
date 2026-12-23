#requires -Version 5.1
param(
    [Parameter(Mandatory)] [string] $SdkRoot,
    [string] $FlutterRoot,
    [switch] $InstallAndroid,
    [switch] $InstallFlutter,
    [switch] $Audit
)
$ErrorActionPreference = 'Stop'

$cmdlineUrl = 'https://dl.google.com/android/repository/commandlinetools-win-17093898_latest.zip'
$cmdlineSha = '38b020bc7228564ced7ca5657410569f2528e1a64d4987d9a3eb5ca19c2fdf4a'

function Add-UserPathEntry([string] $entry) {
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($userPath -split ';' | Where-Object { $_ })
    if ($parts -contains $entry) {
        Write-Host "[ok] PATH contains $entry"
        return
    }
    if ($Audit) {
        Write-Host "[add to PATH] $entry"
    } else {
        [Environment]::SetEnvironmentVariable('Path', (($parts + $entry) -join ';'), 'User')
        Write-Host "[added to PATH] $entry"
    }
}

if ($InstallAndroid) {
    $SdkRoot = [IO.Path]::GetFullPath($SdkRoot)
    $manager = Join-Path $SdkRoot 'cmdline-tools\latest\bin\sdkmanager.bat'
    $checks = @(
        'cmdline-tools\latest\bin\sdkmanager.bat',
        'platform-tools\adb.exe',
        'emulator\emulator.exe',
        'platforms\android-35\android.jar',
        'platforms\android-36\android.jar',
        'build-tools\34.0.0\aapt2.exe',
        'build-tools\35.0.0\aapt2.exe',
        'build-tools\36.0.0\aapt2.exe',
        'ndk\28.2.13676358\source.properties'
    )

    if ($Audit) {
        if (Get-Command java -ErrorAction SilentlyContinue) { Write-Host '[ok] java' }
        else { Write-Host '[missing from PATH] java' }
        foreach ($rel in $checks) {
            if (Test-Path -LiteralPath (Join-Path $SdkRoot $rel) -PathType Leaf) { Write-Host "[ok] Android\$rel" }
            else { Write-Host "[missing] Android\$rel" }
        }
        $currentHome = [Environment]::GetEnvironmentVariable('ANDROID_HOME', 'User')
        if ($currentHome -eq $SdkRoot) { Write-Host "[ok] ANDROID_HOME=$SdkRoot" }
        else { Write-Host "[set env] ANDROID_HOME=$SdkRoot" }
        Add-UserPathEntry (Join-Path $SdkRoot 'platform-tools')
        Add-UserPathEntry (Join-Path $SdkRoot 'cmdline-tools\latest\bin')
    } else {
        [IO.Directory]::CreateDirectory($SdkRoot) | Out-Null
        if (-not (Test-Path -LiteralPath $manager -PathType Leaf)) {
            $temp = Join-Path ([IO.Path]::GetTempPath()) ("pantheon-android-" + [guid]::NewGuid())
            [IO.Directory]::CreateDirectory($temp) | Out-Null
            try {
                $archive = Join-Path $temp 'cmdline-tools.zip'
                curl.exe --fail --location --retry 3 --output $archive $cmdlineUrl
                if ($LASTEXITCODE -ne 0) { throw 'Failed to download Android command-line tools.' }
                if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $cmdlineSha) {
                    throw 'Checksum mismatch for Android command-line tools.'
                }
                Expand-Archive -LiteralPath $archive -DestinationPath "$temp\extract" -Force
                [IO.Directory]::CreateDirectory((Join-Path $SdkRoot 'cmdline-tools')) | Out-Null
                Move-Item -LiteralPath "$temp\extract\cmdline-tools" -Destination (Join-Path $SdkRoot 'cmdline-tools\latest')
            } finally {
                if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force }
            }
        }

        & $manager "--sdk_root=$SdkRoot" `
            'platform-tools' 'emulator' `
            'platforms;android-35' 'platforms;android-36' `
            'build-tools;34.0.0' 'build-tools;35.0.0' 'build-tools;36.0.0' `
            'ndk;28.2.13676358' 'system-images;android-35;google_apis;x86_64'
        if ($LASTEXITCODE -ne 0) { throw 'sdkmanager failed to install Android packages.' }

        foreach ($rel in $checks) {
            if (-not (Test-Path -LiteralPath (Join-Path $SdkRoot $rel) -PathType Leaf)) {
                throw "Missing Android component: $rel"
            }
        }

        [Environment]::SetEnvironmentVariable('ANDROID_HOME', $SdkRoot, 'User')
        Add-UserPathEntry (Join-Path $SdkRoot 'platform-tools')
        Add-UserPathEntry (Join-Path $SdkRoot 'cmdline-tools\latest\bin')
    }
}

if ($InstallFlutter) {
    if (-not $FlutterRoot) { throw 'Specify -FlutterRoot when using -InstallFlutter.' }
    $FlutterRoot = [IO.Path]::GetFullPath($FlutterRoot)
    $flutterBat = Join-Path $FlutterRoot 'bin\flutter.bat'
    if (Test-Path -LiteralPath $flutterBat -PathType Leaf) {
        Write-Host "[ok] Flutter at $FlutterRoot"
    } elseif ($Audit) {
        Write-Host "[missing] Flutter at $FlutterRoot"
    } else {
        [IO.Directory]::CreateDirectory((Split-Path -Parent $FlutterRoot)) | Out-Null
        git.exe clone --branch stable --depth 1 https://github.com/flutter/flutter.git $FlutterRoot
        if ($LASTEXITCODE -ne 0) { throw 'Failed to clone Flutter SDK.' }
        Write-Host "[created] Flutter at $FlutterRoot"
    }
    Add-UserPathEntry (Join-Path $FlutterRoot 'bin')
}
