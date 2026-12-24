#requires -Version 5.1
param(
    [Parameter(Mandatory)] [string] $ModelRoot,
    [string] $RepoRoot = '',
    [string] $SkillsRoot = (Join-Path $HOME '.agents\skills'),
    [switch] $Audit
)
$ErrorActionPreference = 'Stop'

if (-not $RepoRoot) { $RepoRoot = Split-Path -Parent $PSScriptRoot }
$source = Join-Path $RepoRoot 'devices\atlas'
$ModelRoot = [IO.Path]::GetFullPath($ModelRoot)

$artifacts = @(
    @{
        Name = 'llama-b13683-bin-win-cpu-x64.zip'
        Url  = 'https://github.com/ggml-org/llama.cpp/releases/download/b13683/llama-b13683-bin-win-cpu-x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\llama-b13683-bin-win-cpu-x64.zip'
        Sha  = 'ccda6033fdd95d62093ff3239e4ffc5edaf4eb08691e7457c2bc840f85c8e545'
        ExtractTo = Join-Path $ModelRoot 'runtime'
        CheckFile = Join-Path $ModelRoot 'runtime\llama-server.exe'
    },
    @{
        Name = 'ES-1.1.1.40.x64.zip'
        Url  = 'https://www.voidtools.com/ES-1.1.1.40.x64.zip'
        Dest = Join-Path $ModelRoot 'tmp\ES-1.1.1.40.x64.zip'
        Sha  = 'a4e0f429c03f7b768cf777ad25a55c10c1b82ff06d5cae4ac52925b7b19b16ec'
        ExtractTo = Join-Path $ModelRoot 'tools\es'
        CheckFile = Join-Path $ModelRoot 'tools\es\es.exe'
    },
    @{
        Name = 'Qwen3.5-2B-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'Qwen3.5-2B-Q4_K_M.gguf'
        Sha  = 'aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223'
    },
    @{
        Name = 'LFM3-1.7B-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF/resolve/main/LFM3-1.7B-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'LFM3-1.7B-Q4_K_M.gguf'
        Sha  = '3793e1e6e2266919d6e015287221b41100175a98eddaba92e111aed3b05c93c4'
    },
    @{
        Name = 'embeddinggemma-300M-Q8_0.gguf'
        Url  = 'https://huggingface.co/ggml-org/embeddinggemma-300M-GGUF/resolve/main/embeddinggemma-300M-Q8_0.gguf'
        Dest = Join-Path $ModelRoot 'tools\rag\embeddinggemma-300M-Q8_0.gguf'
        Sha  = 'b5ce9d77a3fc4b3b39ccb5643c36777911cc4eb46a66962eadfa3f5f60490d63'
    },
    @{
        Name = 'bge-reranker-v2-m3-Q4_K_M.gguf'
        Url  = 'https://huggingface.co/gpustack/bge-reranker-v2-m3-GGUF/resolve/main/bge-reranker-v2-m3-Q4_K_M.gguf'
        Dest = Join-Path $ModelRoot 'tools\rag\bge-reranker-v2-m3-Q4_K_M.gguf'
        Sha  = 'e186a244ed455b4ab66ec64339ce7427a6ae13f5c0b5e544de96e50f0f8b3673'
    }
)

function Get-AtlasArtifact($url, $dest, $sha) {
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
        model = "atlas/$agent"
        small_model = "atlas/$agent"
        policies = @(
            [ordered]@{ action = 'provider.use'; resource = '*'; effect = 'deny' },
            [ordered]@{ action = 'provider.use'; resource = 'atlas'; effect = 'allow' }
        )
        providers = [ordered]@{
            atlas = [ordered]@{
                name = 'Atlas'
                package = '@opencode/ai/providers/openai-compatible'
                settings = [ordered]@{
                    baseURL = "http://127.0.0.1:$port/v1"
                    apiKey  = "{file:$secretPath}"
                }
                models = [ordered]@{
                    maia = [ordered]@{
                        modelID = 'maia'
                        name = 'Maia Qwen3.5 2B'
                        capabilities = [ordered]@{ tools = $true; input = @('text'); output = @('text') }
                        limit = [ordered]@{ context = 8192; output = 1024 }
                    }
                    hyas = [ordered]@{
                        modelID = 'hyas'
                        name = 'Hyas LFM3 1.7B'
                        capabilities = [ordered]@{ tools = $true; input = @('text'); output = @('text') }
                        limit = [ordered]@{ context = 8192; output = 1024 }
                    }
                }
            }
        }
        agents = [ordered]@{
            title = [ordered]@{ model = "atlas/$agent" }
            compaction = [ordered]@{ model = "atlas/$agent" }
            maia = [ordered]@{
                mode = 'primary'
                model = 'atlas/maia'
                description = 'Read-only local search and Q&A'
                steps = 6
                system = ('Use the available tools for local facts. Never invent file contents. Be concise; keep turns short to avoid AVX1 prefill lag.' + $denyRule)
                permissions = @(
                    [ordered]@{ action = '*'; resource = '*'; effect = 'deny' },
                    [ordered]@{ action = 'read'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'glob'; resource = '*'; effect = 'allow' },
                    [ordered]@{ action = 'grep'; resource = '*'; effect = 'allow' }
                )
            }
            hyas = [ordered]@{
                mode = 'primary'
                model = 'atlas/hyas'
                description = 'Fast utility scripts, SQL, and small edits'
                steps = 6
                system = ('Use the available tools for local facts. Keep edits minimal and focused. Never invent file contents. Be concise; keep turns short to avoid AVX1 prefill lag.' + $denyRule)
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
        'Qwen3.5-2B-Q4_K_M.gguf',
        'LFM3-1.7B-Q4_K_M.gguf',
        'bin\atlas-tools.exe',
        'tools\es\es.exe',
        'tools\rag\embeddinggemma-300M-Q8_0.gguf',
        'tools\rag\bge-reranker-v2-m3-Q4_K_M.gguf',
        'tools\ocr\aegle.py',
        'tools\ocr\env\Scripts\python.exe',
        'state\secret',
        'maia.json',
        'hyas.json'
    )
    foreach ($rel in $expected) {
        $p = Join-Path $ModelRoot $rel
        if (Test-Path -LiteralPath $p -PathType Leaf) { Write-Host "[ok] Models\$rel" }
        else { Write-Host "[missing] Models\$rel" }
    }
} else {
    foreach ($dir in 'runtime','bin','state','tmp','tools\es','tools\rag','tools\ocr','.opencode\plugins') {
        [IO.Directory]::CreateDirectory((Join-Path $ModelRoot $dir)) | Out-Null
    }
    foreach ($item in $artifacts) {
        if ($item.CheckFile -and (Test-Path -LiteralPath $item.CheckFile -PathType Leaf)) {
            Write-Host "[ok] $($item.Name)"
            continue
        }
        Get-AtlasArtifact $item.Url $item.Dest $item.Sha
        if ($item.ExtractTo) {
            Expand-Archive -LiteralPath $item.Dest -DestinationPath $item.ExtractTo -Force
        }
    }

    $toolsManifest = Join-Path $RepoRoot 'projects\atlas-tools\Cargo.toml'
    if ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath $toolsManifest -PathType Leaf)) {
        $env:CARGO_TARGET_DIR = Join-Path $ModelRoot 'tmp\atlas-tools-target'
        cargo build --locked --release --manifest-path $toolsManifest
        if ($LASTEXITCODE -ne 0) { throw 'atlas-tools build failed.' }
        Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\atlas-tools.exe') (Join-Path $ModelRoot 'bin\atlas-tools.exe') -Force
        Write-Host '[built] bin\atlas-tools.exe'
    }

    $ocrPy = Join-Path $ModelRoot 'tools\ocr\env\Scripts\python.exe'
    if (-not (Test-Path -LiteralPath $ocrPy -PathType Leaf) -and (Get-Command uv -ErrorAction SilentlyContinue)) {
        uv venv (Join-Path $ModelRoot 'tools\ocr\env')
        uv pip install --python $ocrPy rapidocr-onnxruntime pillow pypdfium2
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

    foreach ($agent in @('maia', 'hyas')) {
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
        $testFile = Join-Path $source 'tests\atlas-tools.test.mjs'
        if (Test-Path -LiteralPath $testFile -PathType Leaf) {
            node --test $testFile
            if ($LASTEXITCODE -ne 0) { throw 'atlas-tools.test.mjs failed.' }
        }
    }
}

$managedFiles = @(
    @((Join-Path $source 'bin\control.ps1'), (Join-Path $ModelRoot 'bin\control.ps1')),
    @((Join-Path $source 'bin\maia.cmd'), (Join-Path $ModelRoot 'bin\maia.cmd')),
    @((Join-Path $source 'bin\hyas.cmd'), (Join-Path $ModelRoot 'bin\hyas.cmd')),
    @((Join-Path $source 'bin\calypso.cmd'), (Join-Path $ModelRoot 'bin\calypso.cmd')),
    @((Join-Path $source 'bin\aegle.cmd'), (Join-Path $ModelRoot 'bin\aegle.cmd')),
    @((Join-Path $source 'bin\atlas-files.cmd'), (Join-Path $ModelRoot 'bin\atlas-files.cmd')),
    @((Join-Path $source 'opencode\atlas-tools.mjs'), (Join-Path $ModelRoot '.opencode\plugins\atlas-tools.js')),
    @((Join-Path $source 'tools\aegle.py'), (Join-Path $ModelRoot 'tools\ocr\aegle.py')),
    @((Join-Path $RepoRoot 'skills\pantheon\SKILL.md'), (Join-Path $SkillsRoot 'pantheon\SKILL.md'))
)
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
