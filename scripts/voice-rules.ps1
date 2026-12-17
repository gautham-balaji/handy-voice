<#
.SYNOPSIS
  Turns the handy-voice rules on or off in Handy's settings file.

.DESCRIPTION
  Sets settings.voice_rules_enabled in %APPDATA%\com.pais.handy\settings_store.json.
  Handy must not be running (it would overwrite the file). Makes a timestamped
  backup first, keeps every other key, and writes UTF-8 without a BOM.
  Stock Handy never writes settings.voice_rules_enabled. If it is missing,
  -On adds it (Handy reads a missing key as false) and -Off changes nothing.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\voice-rules.ps1 -On
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\voice-rules.ps1 -Off
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, ParameterSetName = 'On')]
    [switch]$On,

    [Parameter(Mandatory = $true, ParameterSetName = 'Off')]
    [switch]$Off,

    # Settings file to edit. Defaults to Handy's; override only for testing.
    [string]$SettingsPath = (Join-Path $env:APPDATA 'com.pais.handy\settings_store.json')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$want = [bool]$On

# 1. Handy rewrites this file while running, so refuse instead of racing it.
$running = @(Get-Process -Name 'handy' -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    $ids = ($running | ForEach-Object { $_.Id }) -join ', '
    throw "Handy is running (handy.exe, PID $ids). Quit it from the tray icon (right-click > Quit), then run this again."
}

if (-not (Test-Path -LiteralPath $SettingsPath -PathType Leaf)) {
    throw "Settings file not found: $SettingsPath"
}

# 2. Parse and validate before touching anything.
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
$raw = [System.IO.File]::ReadAllText($SettingsPath, $utf8NoBom)
try {
    $doc = $raw | ConvertFrom-Json
} catch {
    throw "Settings file is not valid JSON, nothing changed: $SettingsPath ($($_.Exception.Message))"
}

if ($null -eq $doc -or -not ($doc.PSObject.Properties.Name -contains 'settings')) {
    throw "Key path 'settings' not found in $SettingsPath. Nothing changed."
}
$settings = $doc.settings
if ($null -eq $settings -or $settings -isnot [System.Management.Automation.PSCustomObject]) {
    throw "'settings' in $SettingsPath is not a JSON object. Nothing changed."
}
$hasKey = $settings.PSObject.Properties.Name -contains 'voice_rules_enabled'
if ($hasKey) {
    $before = $settings.voice_rules_enabled
    if ($before -isnot [bool]) {
        throw "settings.voice_rules_enabled is '$before', not true/false. Nothing changed."
    }
    Write-Host "voice_rules_enabled before: $($before.ToString().ToLower())"
    if ($before -eq $want) {
        Write-Host "voice_rules_enabled after:  $($want.ToString().ToLower()) (already set, file not modified)"
        return
    }
} else {
    # Stock Handy never writes this key; a missing key means off.
    Write-Host "voice_rules_enabled before: (missing, which Handy reads as false)"
    if (-not $want) {
        Write-Host "voice_rules_enabled after:  false (already off: key missing, file not modified)"
        return
    }
}

# 3. Back up, then write.
$backup = "$SettingsPath.bak-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
Copy-Item -LiteralPath $SettingsPath -Destination $backup
Write-Host "Backup: $backup"

if ($hasKey) {
    $settings.voice_rules_enabled = $want
} else {
    $settings | Add-Member -NotePropertyName 'voice_rules_enabled' -NotePropertyValue $want
}
$json = ConvertTo-Json -InputObject $doc -Depth 100

# Re-read what is about to be written: it must still parse and hold the new value.
$check = $json | ConvertFrom-Json
if ($check.settings.voice_rules_enabled -ne $want) {
    throw "Internal check failed; settings file left unchanged (backup at $backup)."
}

[System.IO.File]::WriteAllText($SettingsPath, $json, $utf8NoBom)
if (-not $hasKey) {
    Write-Host "Added missing key settings.voice_rules_enabled = true"
}

# 4. Report the value as read back from disk.
$after = ([System.IO.File]::ReadAllText($SettingsPath, $utf8NoBom) | ConvertFrom-Json).settings.voice_rules_enabled
Write-Host "voice_rules_enabled after:  $($after.ToString().ToLower())"
