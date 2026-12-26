param(
    [switch] $IncludeVision
)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'Pan'
foreach ($dir in 'runtime','models','tools','private','tmp') {
    New-Item -ItemType Directory -Path (Join-Path $root $dir) -Force | Out-Null
}
function Get-PanArtifact($url, $dest, $sha) {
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
$zip = "$root\runtime\llama-b13576-bin-win-vulkan-x64.zip"
$model = "$root\models\Qwen3.5-4B-Q4_K_M.gguf"
Get-PanArtifact 'https://github.com/ggml-org/llama.cpp/releases/download/b13576/llama-b13576-bin-win-vulkan-x64.zip' $zip 'dd7d9f79e95f381935601a0ceb2044115ebbb73f09ff2d9d7b4ddefacf764472'
Get-PanArtifact 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf' $model '00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
if ($IncludeVision) {
    $mmproj = "$root\models\mmproj-Qwen3.5-4B.gguf"
    Get-PanArtifact 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/mmproj-BF16.gguf' $mmproj '302b92d565080b9cc0281186979ae75a7429ec23d14f6f7607a035539b21f3a6'
}
if (-not (Test-Path "$root\runtime\b13576")) {
    Expand-Archive -LiteralPath $zip -DestinationPath "$root\runtime\b13576"
}
$server = (Get-ChildItem "$root\runtime\b13576" -Recurse -Filter llama-server.exe |
    Select-Object -First 1).FullName
if (-not $server) { throw 'Missing llama-server.exe' }
$keyFile = Join-Path $root 'private\api.key'
if (!(Test-Path -LiteralPath $keyFile)) {
    $bytes = New-Object byte[] 32
    $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
    try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
    $stream = [IO.File]::Open($keyFile, 'CreateNew', 'Write', 'None')
    try {
        $key = [Text.Encoding]::ASCII.GetBytes([Convert]::ToBase64String($bytes))
        $stream.Write($key, 0, $key.Length)
    } finally { $stream.Dispose() }
}
