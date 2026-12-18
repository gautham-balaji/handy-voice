<#
.SYNOPSIS
  Exports the handy-voice commits of the Handy fork as numbered patches.

.DESCRIPTION
  Runs `git format-patch <Base>..<Branch>` in the Handy fork (default:
  handy-upstream\ in this repository) into a temporary folder, then checks
  every patch:
    - no "claude", "anthropic" or "co-authored" anywhere (case-insensitive),
    - every From: line is the expected author,
    - one patch per commit in Base..Branch.
  Only when all checks pass does it delete the old patches\*.patch and copy
  the new ones in. Only commits are exported: uncommitted changes in the
  fork are never included. The fork itself is only read.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\export-patches.ps1
#>
[CmdletBinding()]
param(
    # The Handy fork to export from. Default: handy-upstream\ in this repository.
    [string]$HandyDir,

    # Upstream commit the patches start from (cjpais/Handy).
    [string]$Base = 'da0efb5e',

    # Branch holding the handy-voice commits.
    [string]$Branch = 'voice-layer',

    # Where the patches go. Default: patches\ in this repository.
    [string]$OutDir,

    # Every patch must carry exactly this author.
    [string]$ExpectedAuthor = 'Gautham Balaji <94360380+gautham-balaji@users.noreply.github.com>'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Windows PowerShell 5.1 has no $PSScriptRoot in param defaults, so set them here.
$repo = Split-Path -Parent $PSScriptRoot
if (-not $HandyDir) { $HandyDir = Join-Path $repo 'handy-upstream' }
if (-not $OutDir) { $OutDir = Join-Path $repo 'patches' }

function Invoke-Git {
    # Runs git and stops on a non-zero exit code. Returns stdout lines.
    $out = & git @args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($args -join ' ') failed (exit code $LASTEXITCODE). Nothing changed in $OutDir."
    }
    $out
}

if (-not (Test-Path -LiteralPath (Join-Path $HandyDir '.git'))) {
    throw "Not a git clone: $HandyDir. Nothing changed."
}
$baseSha = Invoke-Git -C $HandyDir rev-parse --verify --quiet "$Base^{commit}"
$tipSha = Invoke-Git -C $HandyDir rev-parse --verify --quiet "refs/heads/$Branch^{commit}"
& git -C $HandyDir merge-base --is-ancestor $baseSha $tipSha
if ($LASTEXITCODE -ne 0) {
    throw "$Base is not an ancestor of $Branch in $HandyDir. Nothing changed."
}
$expected = [int](Invoke-Git -C $HandyDir rev-list --count "$baseSha..$tipSha")
if ($expected -eq 0) {
    throw "$Branch has no commits after $Base. Nothing changed."
}

# Export into a fresh temporary folder first, so a failed check leaves
# patches\ as it was.
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("handy-patches-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Invoke-Git -C $HandyDir format-patch "$baseSha..$tipSha" -o $tmp | Out-Null
    $files = @(Get-ChildItem -LiteralPath $tmp -Filter '*.patch' | Sort-Object Name)

    $problems = New-Object System.Collections.Generic.List[string]
    if ($files.Count -ne $expected) {
        $problems.Add("expected $expected patches, got $($files.Count)")
    }
    foreach ($f in $files) {
        $lines = [System.IO.File]::ReadAllLines($f.FullName)
        $hits = @($lines | Select-String -Pattern 'claude|anthropic|co-authored')
        foreach ($h in $hits) {
            $problems.Add("$($f.Name):$($h.LineNumber): forbidden word")
        }
        $from = @($lines | Where-Object { $_ -like 'From: *' } | Select-Object -First 1)
        if ($from.Count -eq 0) {
            $problems.Add("$($f.Name): no From: line")
        } elseif ($from[0] -cne "From: $ExpectedAuthor") {
            $problems.Add("$($f.Name): unexpected author line: $($from[0])")
        }
    }
    if ($problems.Count -gt 0) {
        $problems | ForEach-Object { Write-Host "  $_" }
        throw "Checks failed; patches\ left unchanged ($OutDir)."
    }

    if (-not (Test-Path -LiteralPath $OutDir)) {
        New-Item -ItemType Directory -Path $OutDir | Out-Null
    }
    Get-ChildItem -LiteralPath $OutDir -Filter '*.patch' | Remove-Item -Force
    foreach ($f in $files) {
        Copy-Item -LiteralPath $f.FullName -Destination $OutDir
    }
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host "Exported $($files.Count) patches ($Base..$Branch) to $OutDir"
Write-Host "Checks passed: no forbidden words; every From: is $ExpectedAuthor."
$files | ForEach-Object { Write-Host "  $($_.Name)" }
