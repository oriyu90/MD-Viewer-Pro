<#
.SYNOPSIS
Remove the per-user file associations registered by MD Viewer Pro.

.DESCRIPTION
Removes only the HKCU keys and values created by register_assoc.ps1.
Extension keys themselves are never deleted; only our ProgIDs are removed
from OpenWithProgids. Default app choices (UserChoice) are untouched.
Safe to run repeatedly. No administrator rights needed.

.NOTES
PowerShell 5.1 compatible, UTF-8 with BOM.
#>

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$ExePath = Join-Path $ScriptDir "MDViewerPro.exe"
if (-not (Test-Path $ExePath)) {
    Write-Error "MDViewerPro.exe not found at: $ScriptDir"
    exit 1
}
$ExePath = (Resolve-Path $ExePath).Path
$Command = "`"$ExePath`" `"%1`""

$ProgIDs = @("MDViewerPro.md", "MDViewerPro.txt", "MDViewerPro.yml")
$Extensions = @(".md", ".markdown", ".mdown", ".mkd", ".txt", ".yml", ".yaml")

function Get-Default([string]$Path) {
    if (-not (Test-Path $Path)) { return $null }
    return (Get-ItemProperty -Path $Path -ErrorAction SilentlyContinue)."(default)"
}
function Remove-Key([string]$Path) {
    if (Test-Path $Path) { Remove-Item -Path $Path -Recurse -Force -ErrorAction SilentlyContinue }
}
function Remove-Value([string]$Path, [string]$Name) {
    if (Test-Path $Path) { Remove-ItemProperty -Path $Path -Name $Name -Force -ErrorAction SilentlyContinue }
}

Write-Host "Unregistering file associations for MD Viewer Pro ($ExePath)"

# 1. ProgIDs (only when their open command still points at this exe)
foreach ($progid in $ProgIDs) {
    $cmdPath = "HKCU:\Software\Classes\$progid\shell\open\command"
    if ((Get-Default $cmdPath) -eq $Command) {
        Remove-Key "HKCU:\Software\Classes\$progid"
        Write-Host "  Removed ProgID: $progid"
    }
}

# 2. Our ProgIDs from OpenWithProgids (leave other apps and defaults alone)
foreach ($ext in $Extensions) {
    foreach ($progid in $ProgIDs) {
        Remove-Value "HKCU:\Software\Classes\$ext\OpenWithProgids" $progid
    }
}

# 3. Applications\MDViewerPro.exe
$app = "HKCU:\Software\Classes\Applications\MDViewerPro.exe"
if (-not (Test-Path $app) -or (Get-Default "$app\shell\open\command") -eq $Command) {
    Remove-Key $app
}

# 4. App Paths (only when it points at this exe)
$appPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\MDViewerPro.exe"
if ((Get-Default $appPath) -eq $ExePath) {
    Remove-Key $appPath
}

# 5. Capabilities and the RegisteredApplications value
Remove-Key "HKCU:\Software\MDViewerPro\Capabilities"
Remove-Value "HKCU:\Software\RegisteredApplications" "MDViewerPro"
$mdv = "HKCU:\Software\MDViewerPro"
if (Test-Path $mdv) {
    $children = @(Get-ChildItem -Path $mdv -ErrorAction SilentlyContinue)
    $props = @((Get-ItemProperty -Path $mdv -ErrorAction SilentlyContinue).PSObject.Properties |
        Where-Object { $_.Name -notin @("PSPath", "PSParentPath", "PSChildName", "PSProvider", "PSDrive") })
    if ($children.Count -eq 0 -and $props.Count -eq 0) { Remove-Key $mdv }
}

Write-Host "File associations unregistered successfully."
exit 0
