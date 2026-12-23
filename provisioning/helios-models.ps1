#requires -Version 5.1
param(
    [Parameter(Mandatory)] [string] $ModelRoot,
    [string] $RepoRoot = (Split-Path -Parent $PSScriptRoot),
    [string] $SkillsRoot = (Join-Path $HOME '.agents\skills'),
    [switch] $Audit
)
$ErrorActionPreference = 'Stop'

$source = Join-Path $RepoRoot 'devices\helios'
$ModelRoot = [IO.Path]::GetFullPath($ModelRoot)

$artifacts = @(
    @{
        Name = 'llama-b13597-bin-win-cuda-12.4-x64.zip'
        Url  = 'https://github.com/ggml-org/llama.cpp/releases/download/b13597/llama-b13597-bin-win-cuda-12.4-x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\llama-b13597-bin-win-cuda-12.4-x64.zip'
        Sha  = 'b915c6c05050852fc3167bb781ff173102e4a4942c547b80a5bd080060f55a0c'
        ExtractToRuntime = $true
    },
    @{
        Name = 'cudart-llama-bin-win-cuda-12.4-x64.zip'
        Url  = 'https://github.com/ggml-org/llama.cpp/releases/download/b13597/cudart-llama-bin-win-cuda-12.4-x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\cudart-llama-bin-win-cuda-12.4-x64.zip'
        Sha  = '8c79a9b226de4b3cacfd1f83d24f962d0773be79f1e7b75c6af4ded7e32ae1d6'
        ExtractToRuntime = $true
    },
    @{
        Name = 'Qwen3.5-4B-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3.5-4B-Q4_K_M.gguf'
        Sha  = '00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
        ExtractToRuntime = $false
    },
    @{
        Name = 'Qwen3.5-9B-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/3885219b6810b007914f3a7950a8d1b469d598a5/Qwen3.5-9B-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3.5-9B-Q4_K_M.gguf'
        Sha  = '03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8'
        ExtractToRuntime = $false
    }
)

function Get-HeliosArtifact($url, $dest, $sha) {
    if (-not (Test-Path -LiteralPath $dest)) {
        curl.exe --fail --location --retry 3 --output "$dest.part" $url
        if ($LASTEXITCODE -ne 0) { throw "Download failed for $dest" }
        if ((Get-FileHash -LiteralPath "$dest.part" -Algorithm SHA256).Hash -ne $sha) {
            throw "Checksum mismatch for $dest.part"
        }
        Move-Item -LiteralPath "$dest.part" -Destination $dest
    }
    if ((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash -ne $sha) {
        throw "Unexpected existing file at $dest"
    }
}

function Copy-ManagedFile($from, $to) {
    $label = Split-Path -Leaf $to
    if (Test-Path -LiteralPath $to -PathType Leaf) {
        $a = ([IO.File]::ReadAllText($from) -replace "`r`n", "`n")
        $b = ([IO.File]::ReadAllText($to) -replace "`r`n", "`n")
        if ($a -ceq $b) { Write-Host "[ok] $label" }
        else { Write-Host "[keep] $label differs, review manually" }
    } elseif ($Audit) {
        Write-Host "[create] $label"
    } else {
        [IO.Directory]::CreateDirectory((Split-Path -Parent $to)) | Out-Null
        [IO.File]::Copy($from, $to, $false)
        Write-Host "[created] $label"
    }
}

function New-ProfileTemplate($agent, $port, $steps) {
    $modelTitle = if ($agent -eq 'circe') { 'Circe (Qwen3.5 4B)' } else { 'Phaethon (Qwen3.5 9B)' }
    $obj = [ordered]@{
        '$schema' = 'https://opencode.ai/config.json'
        providers = [ordered]@{
            helios = [ordered]@{
                type = 'openai-compat'
                name = 'Helios Local'
                settings = [ordered]@{
                    baseURL = "http://127.0.0.1:$port/v1"
                    apiKey  = '{file:state/secret}'
                }
                models = [ordered]@{
                    $agent = [ordered]@{
                        name = $modelTitle
                        limit = [ordered]@{
                            context = 16384
                            output  = 2048
                        }
                    }
                }
            }
        }
        enabled_providers = @('helios')
        model = "helios/$agent"
        small_model = "helios/$agent"
        compaction = [ordered]@{ auto = $false }
        agents = [ordered]@{
            title = [ordered]@{ model = "helios/$agent" }
            compaction = [ordered]@{ model = "helios/$agent" }
            $agent = [ordered]@{
                model = "helios/$agent"
                steps = $steps
            }
        }
    }
    return ($obj | ConvertTo-Json -Depth 8)
}

if ($Audit) {
    foreach ($rel in 'runtime\llama-server.exe','Qwen3.5-4B-Q4_K_M.gguf','Qwen3.5-9B-Q4_K_M.gguf','state\secret','circe.json','phaethon.json') {
        $p = Join-Path $ModelRoot $rel
        if (Test-Path -LiteralPath $p -PathType Leaf) { Write-Host "[ok] Models\$rel" }
        else { Write-Host "[missing] Models\$rel" }
    }
} else {
    foreach ($dir in 'runtime','bin','state','tmp','workflow-d\suites','workflow-d\runs','.opencode\plugins') {
        [IO.Directory]::CreateDirectory((Join-Path $ModelRoot $dir)) | Out-Null
    }
    $serverExe = Join-Path $ModelRoot 'runtime\llama-server.exe'
    $needRuntime = -not (Test-Path -LiteralPath $serverExe -PathType Leaf)
    foreach ($item in $artifacts) {
        if ($item.ExtractToRuntime -and -not $needRuntime) {
            Write-Host "[ok] runtime\llama-server.exe"
            continue
        }
        Get-HeliosArtifact $item.Url $item.Dest $item.Sha
        if ($item.ExtractToRuntime) {
            Expand-Archive -LiteralPath $item.Dest -DestinationPath (Join-Path $ModelRoot 'runtime') -Force
        }
    }
    if (-not (Test-Path -LiteralPath $serverExe -PathType Leaf)) {
        throw "Missing $serverExe after extraction."
    }

    $keyFile = Join-Path $ModelRoot 'state\secret'
    if (-not (Test-Path -LiteralPath $keyFile -PathType Leaf)) {
        $bytes = New-Object byte[] 32
        $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
        try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
        $stream = [IO.File]::Open($keyFile, 'CreateNew', 'Write', 'None')
        try {
            $key = [Text.Encoding]::ASCII.GetBytes([Convert]::ToBase64String($bytes))
            $stream.Write($key, 0, $key.Length)
        } finally { $stream.Dispose() }
        Write-Host '[created] state\secret'
    } else {
        Write-Host '[ok] state\secret'
    }

    foreach ($spec in @(@('circe', 8081, 6), @('phaethon', 8082, 8))) {
        $profilePath = Join-Path $ModelRoot "$($spec[0]).json"
        if (-not (Test-Path -LiteralPath $profilePath -PathType Leaf)) {
            $json = New-ProfileTemplate $spec[0] $spec[1] $spec[2]
            [IO.File]::WriteAllText($profilePath, $json, [Text.UTF8Encoding]::new($false))
            Write-Host "[created] $($spec[0]).json"
        } else {
            Write-Host "[ok] $($spec[0]).json"
        }
    }

    if (Get-Command node -ErrorAction SilentlyContinue) {
        $testFile = Join-Path $source 'tests\helios-tools.test.mjs'
        if (Test-Path -LiteralPath $testFile -PathType Leaf) {
            node --test $testFile
            if ($LASTEXITCODE -ne 0) { throw 'helios-tools unit tests failed.' }
        }
    }
}

$managedFiles = @(
    @((Join-Path $source 'bin\control.ps1'), (Join-Path $ModelRoot 'bin\control.ps1')),
    @((Join-Path $source 'bin\circe.cmd'), (Join-Path $ModelRoot 'bin\circe.cmd')),
    @((Join-Path $source 'bin\phaethon.cmd'), (Join-Path $ModelRoot 'bin\phaethon.cmd')),
    @((Join-Path $source 'bin\workflow-d.cmd'), (Join-Path $ModelRoot 'bin\workflow-d.cmd')),
    @((Join-Path $source 'opencode\helios-tools.mjs'), (Join-Path $ModelRoot '.opencode\plugins\helios-tools.js')),
    @((Join-Path $source 'workflow-d\run.cjs'), (Join-Path $ModelRoot 'workflow-d\run.cjs')),
    @((Join-Path $source 'workflow-d\reporter.cjs'), (Join-Path $ModelRoot 'workflow-d\reporter.cjs')),
    @((Join-Path $source 'workflow-d\SKILL.md'), (Join-Path $ModelRoot 'workflow-d\SKILL.md')),
    @((Join-Path $source 'workflow-d\SKILL.md'), (Join-Path $SkillsRoot 'workflow-d\SKILL.md'))
)
foreach ($suite in (Get-ChildItem (Join-Path $source 'workflow-d\suites') -Filter '*.test.cjs' -ErrorAction SilentlyContinue)) {
    $managedFiles += ,@($suite.FullName, (Join-Path $ModelRoot "workflow-d\suites\$($suite.Name)"))
}
foreach ($pair in $managedFiles) {
    Copy-ManagedFile $pair[0] $pair[1]
}

$binDir = Join-Path $ModelRoot 'bin'
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$parts = @($userPath -split ';' | Where-Object { $_ })
if ($parts -notcontains $binDir) {
    if ($Audit) { Write-Host "[add to PATH] $binDir" }
    else {
        [Environment]::SetEnvironmentVariable('Path', (($parts + $binDir) -join ';'), 'User')
        Write-Host "[added to PATH] $binDir"
    }
} else {
    Write-Host "[ok] PATH contains $binDir"
}
