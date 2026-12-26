#requires -Version 5.1
param(
    [Parameter(Mandatory)] [string] $ModelRoot,
    [string] $RepoRoot = '',
    [string] $SkillsRoot = (Join-Path $HOME '.agents\skills'),
    [switch] $Audit
)
$ErrorActionPreference = 'Stop'

if (-not $RepoRoot) { $RepoRoot = Split-Path -Parent $PSScriptRoot }
$source = Join-Path $RepoRoot 'devices\helios'
$ModelRoot = [IO.Path]::GetFullPath($ModelRoot)

$artifacts = @(
    @{
        Name = 'llama-b13597-bin-win-cuda-12.4-x64.zip'
        Url  = 'https://github.com/ggml-org/llama.cpp/releases/download/b13597/llama-b13597-bin-win-cuda-12.4-x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\llama-b13597-bin-win-cuda-12.4-x64.zip'
        Sha  = 'b915c6c05050852fc3167bb781ff173102e4a4942c547b80a5bd080060f55a0c'
        ExtractTo = Join-Path $ModelRoot 'runtime'
        CheckFile = Join-Path $ModelRoot 'runtime\llama-server.exe'
    },
    @{
        Name = 'cudart-llama-bin-win-cuda-12.4-x64.zip'
        Url  = 'https://github.com/ggml-org/llama.cpp/releases/download/b13597/cudart-llama-bin-win-cuda-12.4-x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\cudart-llama-bin-win-cuda-12.4-x64.zip'
        Sha  = '8c79a9b226de4b3cacfd1f83d24f962d0773be79f1e7b75c6af4ded7e32ae1d6'
        ExtractTo = Join-Path $ModelRoot 'runtime'
        CheckFile = Join-Path $ModelRoot 'runtime\llama-server.exe'
    },
    @{
        Name = 'Qwen3.5-4B-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3.5-4B-Q4_K_M.gguf'
        Sha  = '00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
    },
    @{
        Name = 'mmproj-Qwen3.5-4B.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/mmproj-BF16.gguf'
        Dest = Join-Path $ModelRoot 'mmproj-Qwen3.5-4B.gguf'
        Sha  = '302b92d565080b9cc0281186979ae75a7429ec23d14f6f7607a035539b21f3a6'
    },
    @{
        Name = 'Qwen3.5-9B-IQ4_XS.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/main/Qwen3.5-9B-IQ4_XS.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3.5-9B-IQ4_XS.gguf'
        Sha  = '7e918aeca06c52bcb528ea6b04b4ec957e75ee8c0a73138854c0dfcf371ea429'
    },
    @{
        Name = 'Qwen3-Embedding-0.6B-Q8_0.gguf'
        Url  = 'https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/resolve/main/Qwen3-Embedding-0.6B-Q8_0.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3-Embedding-0.6B-Q8_0.gguf'
        Sha  = '06507c7b42688469c4e7298b0a1e16deff06caf291cf0a5b278c308249c3e439'
    },
    @{
        Name = 'ggml-base.en-q5_1.bin'
        Url  = 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en-q5_1.bin'
        Dest = Join-Path $ModelRoot 'tools\whisper\ggml-base.en-q5_1.bin'
        Sha  = '4baf70dd0d7c4247ba2b81fafd9c01005ac77c2f9ef064e00dcf195d0e2fdd2f'
    },
    @{
        Name = 'ggml-large-v3-turbo-q5_0.bin'
        Url  = 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin'
        Dest = Join-Path $ModelRoot 'tools\whisper\ggml-large-v3-turbo-q5_0.bin'
        Sha  = '394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2'
    },
    @{
        Name = 'GLM-OCR-Q8_0.gguf'
        Url  = 'https://huggingface.co/ggml-org/GLM-OCR-GGUF/resolve/main/GLM-OCR-Q8_0.gguf'
        Dest = Join-Path $ModelRoot 'tools\ocr\GLM-OCR-Q8_0.gguf'
        Sha  = '45bc244a6446aff850521dc41f18bc8d7105ad5f0c2c8c28af04e7cc4f4d50b1'
    },
    @{
        Name = 'mmproj-GLM-OCR-Q8_0.gguf'
        Url  = 'https://huggingface.co/ggml-org/GLM-OCR-GGUF/resolve/main/mmproj-GLM-OCR-Q8_0.gguf'
        Dest = Join-Path $ModelRoot 'tools\ocr\mmproj-GLM-OCR-Q8_0.gguf'
        Sha  = '9c4b58e33e316ed142eb5dcb41abec3844d3e6e5dc361ffb782c3fa9d175141f'
    }
)

function Get-HeliosArtifact($url, $dest, $sha) {
    [IO.Directory]::CreateDirectory((Split-Path -Parent $dest)) | Out-Null
    if (-not (Test-Path -LiteralPath $dest)) {
        curl.exe --fail --location --retry 3 --output "$dest.part" $url
        if ($LASTEXITCODE -ne 0) { throw "Download failed for $dest" }
        if ($sha -and ((Get-FileHash -LiteralPath "$dest.part" -Algorithm SHA256).Hash -ne $sha)) {
            throw "Checksum mismatch for $dest.part"
        }
        Move-Item -LiteralPath "$dest.part" -Destination $dest
    }
    if ($sha -and ((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash -ne $sha)) {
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

function New-ProfileTemplate($agent, $port) {
    $denyRule = ' A rejected permission ends the entire turn. If a tool says it cannot ask for permission or the request was rejected, reply only Denied. Never call another tool or retry the rejected tool.'
    $secretPath = ($ModelRoot -replace '\\', '/') + '/state/secret'
    $obj = [ordered]@{
        share = 'disabled'
        websearch = $false
        compaction = [ordered]@{ auto = $false }
        model = "helios/$agent"
        small_model = "helios/$agent"
        policies = @(
            [ordered]@{ action = 'provider.use'; resource = '*'; effect = 'deny' },
            [ordered]@{ action = 'provider.use'; resource = 'helios'; effect = 'allow' }
        )
        providers = [ordered]@{
            helios = [ordered]@{
                name = 'Helios'
                package = '@opencode/ai/providers/openai-compatible'
                settings = [ordered]@{
                    baseURL = "http://127.0.0.1:$port/v1"
                    apiKey  = "{file:$secretPath}"
                }
                models = [ordered]@{
                    circe = [ordered]@{
                        modelID = 'circe'
                        name = 'Circe Qwen3.5 4B'
                        capabilities = [ordered]@{ tools = $true; input = @('text'); output = @('text') }
                        limit = [ordered]@{ context = 16384; output = 2048 }
                    }
                    phaethon = [ordered]@{
                        modelID = 'phaethon'
                        name = 'Phaethon Qwen3.5 9B'
                        capabilities = [ordered]@{ tools = $true; input = @('text'); output = @('text') }
                        limit = [ordered]@{ context = 16384; output = 2048 }
                    }
                }
            }
        }
        agents = [ordered]@{
            title = [ordered]@{ model = "helios/$agent" }
            compaction = [ordered]@{ model = "helios/$agent" }
            circe = [ordered]@{
                mode = 'primary'
                model = 'helios/circe'
                description = 'Read-only local search'
                steps = 6
                system = ('Use the available tools for local facts. Never invent file contents. Be concise.' + $denyRule)
                permissions = @(
                    [ordered]@{ action = '*'; resource = '*'; effect = 'deny' },
                    [ordered]@{ action = 'read'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'glob'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'grep'; resource = '*'; effect = 'allow' }
                )
            }
            phaethon = [ordered]@{
                mode = 'primary'
                model = 'helios/phaethon'
                description = 'Diagnose and verify small changes'
                steps = 8
                system = ('For debugging, infer the intended contract independently from names, documentation and tests. State any assumptions. Separate expected behavior from observed behavior. A regression test for a suspected bug must fail on the buggy implementation. Avoid redundant reads. Use the available tools for local facts. Never invent file contents. Be concise.' + $denyRule)
                permissions = @(
                    [ordered]@{ action = '*'; resource = '*'; effect = 'deny' },
                    [ordered]@{ action = 'read'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'glob'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'grep'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'shell'; resource = '*'; effect = 'ask' },
                    [ordered]@{ action = 'edit'; resource = '*'; effect = 'ask' }
                )
            }
        }
        default_agent = $agent
    }
    return ($obj | ConvertTo-Json -Depth 10)
}

if ($Audit) {
    $expected = @(
        'runtime\llama-server.exe',
        'runtime\llama-mtmd-cli.exe',
        'Qwen3.5-4B-Q4_K_M.gguf',
        'mmproj-Qwen3.5-4B.gguf',
        'Qwen3.5-9B-IQ4_XS.gguf',
        'Qwen3-Embedding-0.6B-Q8_0.gguf',
        'chariot\chariot-search.exe',
        'chariot\chariot-fast.exe',
        'chariot\cpu\llama-server.exe',
        'tools\es\es.exe',
        'tools\whisper\whisper-cli.exe',
        'tools\whisper\ggml-base.en-q5_1.bin',
        'tools\whisper\ggml-large-v3-turbo-q5_0.bin',
        'tools\ocr\GLM-OCR-Q8_0.gguf',
        'tools\ocr\mmproj-GLM-OCR-Q8_0.gguf',
        'state\secret',
        'circe.json',
        'phaethon.json'
    )
    foreach ($rel in $expected) {
        $p = Join-Path $ModelRoot $rel
        if (Test-Path -LiteralPath $p -PathType Leaf) { Write-Host "[ok] Models\$rel" }
        else { Write-Host "[missing] Models\$rel" }
    }
} else {
    foreach ($dir in 'runtime','bin','state','tmp','chariot\suites','chariot\runs','chariot\cpu','tools\es','tools\whisper','tools\ocr','.opencode\plugins') {
        [IO.Directory]::CreateDirectory((Join-Path $ModelRoot $dir)) | Out-Null
    }
    foreach ($item in $artifacts) {
        if ($item.CheckFile -and (Test-Path -LiteralPath $item.CheckFile -PathType Leaf)) {
            Write-Host "[ok] $($item.Name)"
            continue
        }
        Get-HeliosArtifact $item.Url $item.Dest $item.Sha
        if ($item.ExtractTo) {
            Expand-Archive -LiteralPath $item.Dest -DestinationPath $item.ExtractTo -Force
        }
    }
    $serverExe = Join-Path $ModelRoot 'runtime\llama-server.exe'
    if (-not (Test-Path -LiteralPath $serverExe -PathType Leaf)) {
        throw "Missing $serverExe after extraction."
    }

    # Populate CPU-only llama.cpp subset for fast warm embedding server startup.
    $cpuDir = Join-Path $ModelRoot 'chariot\cpu'
    Get-ChildItem (Join-Path $ModelRoot 'runtime') -File |
        Where-Object Name -Match '^(llama-server\.exe|ggml(-base|-cpu-alderlake|-cpu-x64)?\.dll|libomp\.dll|llama(-common|-server-impl)?\.dll|mtmd\.dll)$' |
        Copy-Item -Destination $cpuDir -Force

    # Install portable Everything CLI (es.exe 1.1.1.40) and whisper.cpp OpenBLAS CLI.
    $esExe = Join-Path $ModelRoot 'tools\es\es.exe'
    if (-not (Test-Path -LiteralPath $esExe -PathType Leaf)) {
        $esZip = Join-Path $ModelRoot 'tmp\ES-1.1.1.40.x64.zip'
        Get-HeliosArtifact 'https://www.voidtools.com/ES-1.1.1.40.x64.zip' $esZip $null
        Expand-Archive -LiteralPath $esZip -DestinationPath (Join-Path $ModelRoot 'tools\es') -Force
        Remove-Item -LiteralPath $esZip -Force -ErrorAction SilentlyContinue
    }
    $whisperExe = Join-Path $ModelRoot 'tools\whisper\whisper-cli.exe'
    if (-not (Test-Path -LiteralPath $whisperExe -PathType Leaf)) {
        $wZip = Join-Path $ModelRoot 'tmp\whisper-blas-bin-x64.zip'
        Get-HeliosArtifact 'https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-blas-bin-x64.zip' $wZip $null
        $wDir = Join-Path $ModelRoot 'tools\whisper'
        Expand-Archive -LiteralPath $wZip -DestinationPath $wDir -Force
        Get-ChildItem (Join-Path $wDir 'Release') -File -ErrorAction SilentlyContinue | Move-Item -Destination $wDir -Force
        Remove-Item (Join-Path $wDir 'Release') -Recurse -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $wZip -Force -ErrorAction SilentlyContinue
    }

    # Build chariot-search.exe and chariot-fast.exe when Cargo is available.
    $searchManifest = Join-Path $RepoRoot 'projects\chariot-search\Cargo.toml'
    if ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath $searchManifest -PathType Leaf)) {
        $env:CARGO_TARGET_DIR = Join-Path $ModelRoot 'tmp\search-target'
        cargo build --locked --release --manifest-path $searchManifest
        if ($LASTEXITCODE -ne 0) { throw 'chariot-search build failed.' }
        Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\chariot-search.exe') (Join-Path $ModelRoot 'chariot\chariot-search.exe') -Force
    }
    $cliManifest = Join-Path $RepoRoot 'projects\chariot-cli\Cargo.toml'
    if ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath $cliManifest -PathType Leaf)) {
        $env:CARGO_TARGET_DIR = Join-Path $ModelRoot 'tmp\cli-target'
        cargo build --release --manifest-path $cliManifest
        if ($LASTEXITCODE -ne 0) { throw 'chariot-cli build failed.' }
        Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\chariot-fast.exe') (Join-Path $ModelRoot 'chariot\chariot-fast.exe') -Force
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

    foreach ($agent in @('circe', 'phaethon')) {
        $profilePath = Join-Path $ModelRoot "$agent.json"
        if (-not (Test-Path -LiteralPath $profilePath -PathType Leaf)) {
            $json = New-ProfileTemplate $agent 18089
            [IO.File]::WriteAllText($profilePath, $json, [Text.UTF8Encoding]::new($false))
            Write-Host "[created] $agent.json"
        } else {
            Write-Host "[ok] $agent.json"
        }
    }

    if (Get-Command node -ErrorAction SilentlyContinue) {
        foreach ($relTest in @('tests\helios-tools.test.mjs', 'tests\chariot.test.cjs')) {
            $testFile = Join-Path $source $relTest
            if (Test-Path -LiteralPath $testFile -PathType Leaf) {
                node --test $testFile
                if ($LASTEXITCODE -ne 0) { throw "$relTest failed." }
            }
        }
    }
}

$managedFiles = @(
    @((Join-Path $source 'bin\control.ps1'), (Join-Path $ModelRoot 'bin\control.ps1')),
    @((Join-Path $source 'bin\circe.cmd'), (Join-Path $ModelRoot 'bin\circe.cmd')),
    @((Join-Path $source 'bin\phaethon.cmd'), (Join-Path $ModelRoot 'bin\phaethon.cmd')),
    @((Join-Path $source 'bin\chariot.cmd'), (Join-Path $ModelRoot 'bin\chariot.cmd')),
    @((Join-Path $source 'opencode\helios-tools.mjs'), (Join-Path $ModelRoot '.opencode\plugins\helios-tools.js')),
    @((Join-Path $source 'chariot\run.cjs'), (Join-Path $ModelRoot 'chariot\run.cjs')),
    @((Join-Path $source 'chariot\reporter.cjs'), (Join-Path $ModelRoot 'chariot\reporter.cjs')),
    @((Join-Path $source 'chariot\SKILL.md'), (Join-Path $ModelRoot 'chariot\SKILL.md')),
    @((Join-Path $source 'chariot\SKILL.md'), (Join-Path $SkillsRoot 'chariot\SKILL.md')),
    @((Join-Path $RepoRoot 'skills\pantheon\SKILL.md'), (Join-Path $SkillsRoot 'pantheon\SKILL.md'))
)
foreach ($suite in (Get-ChildItem (Join-Path $source 'chariot\suites') -Filter '*.test.cjs' -ErrorAction SilentlyContinue)) {
    $managedFiles += ,@($suite.FullName, (Join-Path $ModelRoot "chariot\suites\$($suite.Name)"))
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
