<#
.SYNOPSIS
  Recreates the patched Handy (the handy-voice fork) from patches\.

.DESCRIPTION
  1. Refuses if the target folder exists and is not empty.
  2. Clones https://github.com/cjpais/Handy.git into it, checks out the base
     commit and creates branch voice-layer there.
  3. Applies patches\*.patch in order with `git am --3way`. Each commit keeps
     its author from the patch; the committer is your own git identity.
  4. Prints how to build. It never runs a build.
  On any failure it stops and says what state the target folder is in.

  The fork's src-tauri\Cargo.toml uses the rules engine as a path dependency
  (../../rules-engine), so the target must sit next to rules-engine\, which is
  what the default target does.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\apply-patches.ps1
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\apply-patches.ps1 -Target D:\work\handy-upstream
#>
[CmdletBinding()]
param(
    # Folder to create. Default: handy-upstream\ in this repository.
    [Parameter(Position = 0)]
    [string]$Target,

    # Upstream repository and the commit the patches start from.
    [string]$Repository = 'https://github.com/cjpais/Handy.git',
    [string]$Base = 'da0efb5e43273ce8bd5901362079726b9843d62d',
    [string]$Branch = 'voice-layer'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Windows PowerShell 5.1 has no $PSScriptRoot in param defaults, so set them here.
$repo = Split-Path -Parent $PSScriptRoot
$patchDir = Join-Path $repo 'patches'
if (-not $Target) { $Target = Join-Path $repo 'handy-upstream' }
$Target = [System.IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Target))

function Stop-Apply([string]$message) {
    Write-Host ''
    Write-Host "FAILED: $message" -ForegroundColor Red
    exit 1
}

# --- Checks before anything is created -----------------------------------

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Stop-Apply 'git is not on PATH. Nothing was created.'
}
# git am needs a committer identity; check now rather than half-way through.
& git var GIT_COMMITTER_IDENT *> $null
if ($LASTEXITCODE -ne 0) {
    Stop-Apply 'git has no user.name / user.email set (git am needs one). Set them with git config --global, then run this again. Nothing was created.'
}

$patches = @(Get-ChildItem -LiteralPath $patchDir -Filter '*.patch' -ErrorAction SilentlyContinue | Sort-Object Name)
if ($patches.Count -eq 0) {
    Stop-Apply "No patches found in $patchDir. Nothing was created."
}

if (Test-Path -LiteralPath $Target) {
    if (-not (Test-Path -LiteralPath $Target -PathType Container)) {
        Stop-Apply "$Target exists and is a file. Nothing was changed."
    }
    if (@(Get-ChildItem -LiteralPath $Target -Force).Count -gt 0) {
        Stop-Apply "$Target exists and is not empty. Choose another -Target, or move that folder away first. Nothing was changed."
    }
}

Write-Host "Target:  $Target"
Write-Host "Base:    $Base"
Write-Host "Patches: $($patches.Count) in $patchDir"
Write-Host ''

# --- Clone and branch ----------------------------------------------------

& git clone $Repository $Target
if ($LASTEXITCODE -ne 0) {
    Stop-Apply "git clone failed. $Target may hold a partial clone: delete it before running this again. No patches were applied."
}

& git -C $Target cat-file -e "$Base^{commit}" 2>$null
if ($LASTEXITCODE -ne 0) {
    Stop-Apply "The clone has no commit $Base. $Target holds a plain clone of $Repository with no patches applied; delete it before running this again."
}

& git -C $Target checkout -b $Branch $Base
if ($LASTEXITCODE -ne 0) {
    Stop-Apply "Could not create branch $Branch at $Base. $Target holds a plain clone with no patches applied; delete it before running this again."
}

# --- Apply ----------------------------------------------------------------

$paths = @($patches | ForEach-Object { $_.FullName })
& git -C $Target am --3way @paths
if ($LASTEXITCODE -ne 0) {
    $done = & git -C $Target rev-list --count "$Base..HEAD"
    Stop-Apply (@(
        "git am stopped. $Target is HALF-APPLIED: $done of $($patches.Count) patches are committed on $Branch,"
        "and a git am session is still open there."
        "  To inspect:  git -C `"$Target`" am --show-current-patch=diff"
        "  To give up:  git -C `"$Target`" am --abort, then delete $Target and run this again."
    ) -join [Environment]::NewLine)
}

$count = [int](& git -C $Target rev-list --count "$Base..HEAD")
if ($count -ne $patches.Count) {
    Stop-Apply "Expected $($patches.Count) new commits on $Branch, found $count. Check $Target before using it."
}

# --- Next steps (this script never builds) --------------------------------

$rulesEngine = Join-Path (Split-Path -Parent $Target) 'rules-engine'
Write-Host ''
Write-Host "Done: $count patches applied on branch $Branch in $Target"
Write-Host ''
Write-Host 'To build and run (see docs\BUILDING.md):'
Write-Host "  cd `"$Target`""
Write-Host '  bun install'
Write-Host '  bun tauri dev'
Write-Host ''
Write-Host 'The rules engine must sit at ../../rules-engine relative to handy-upstream\src-tauri,'
Write-Host "that is at $rulesEngine"
if (-not (Test-Path -LiteralPath (Join-Path $rulesEngine 'Cargo.toml'))) {
    Write-Host "WARNING: $rulesEngine\Cargo.toml not found; the build will fail until rules-engine\ is there." -ForegroundColor Yellow
}
