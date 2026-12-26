#requires -Version 5.1
# Only explicitly selected, public upstream directories. Leave installed skills alone.
param(
    [string] $SkillsRoot = (Join-Path $HOME '.agents\skills'),
    [switch] $Audit
)
$ErrorActionPreference = 'Stop'

$revision = '6634aff3416b6cd9cc6ac825ab68349096ff35eb'
$paths = @(
    'engineering/codebase-design',
    'engineering/domain-modeling',
    'productivity/grilling',
    'in-progress/software-factory'
)

$temp = $null
try {
    foreach ($rel in $paths) {
        $name = Split-Path -Leaf $rel
        $target = Join-Path $SkillsRoot $name
        if (Test-Path -LiteralPath $target) {
            Write-Host "[keep] $name"
            continue
        }
        if ($Audit) {
            Write-Host "[install skill] $name"
            continue
        }
        if (-not $temp) {
            $temp = Join-Path ([IO.Path]::GetTempPath()) ("pantheon-skills-" + [guid]::NewGuid())
            [IO.Directory]::CreateDirectory($temp) | Out-Null
            git.exe init -q $temp
            if ($LASTEXITCODE -ne 0) { throw 'git init failed for skills.' }
            git.exe -C $temp fetch --depth=1 https://github.com/mattpocock/skills.git $revision
            if ($LASTEXITCODE -ne 0) { throw 'git fetch failed for skills.' }
            git.exe -C $temp checkout -q --detach $revision
            if ($LASTEXITCODE -ne 0) { throw 'git checkout failed for skills.' }
        }
        $from = Join-Path $temp ("skills\" + $rel.Replace('/', '\'))
        if (-not (Test-Path -LiteralPath (Join-Path $from 'SKILL.md') -PathType Leaf)) {
            throw "Missing SKILL.md for $name"
        }
        [IO.Directory]::CreateDirectory($SkillsRoot) | Out-Null
        Copy-Item -LiteralPath $from -Destination $target -Recurse
        Write-Host "[installed skill] $name"
    }
    $pantheonSrc = Join-Path (Split-Path -Parent $PSScriptRoot) 'skills\pantheon\SKILL.md'
    if (Test-Path -LiteralPath $pantheonSrc -PathType Leaf) {
        $pantheonDst = Join-Path $SkillsRoot 'pantheon\SKILL.md'
        if (Test-Path -LiteralPath $pantheonDst -PathType Leaf) {
            Write-Host '[keep] pantheon'
        } elseif ($Audit) {
            Write-Host '[install skill] pantheon'
        } else {
            [IO.Directory]::CreateDirectory((Split-Path -Parent $pantheonDst)) | Out-Null
            Copy-Item -LiteralPath $pantheonSrc -Destination $pantheonDst
            Write-Host '[installed skill] pantheon'
        }
    }
} finally {
    if ($temp -and (Test-Path -LiteralPath $temp)) {
        Remove-Item -LiteralPath $temp -Recurse -Force
    }
}
