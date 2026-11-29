<#
.SYNOPSIS
Register file associations for MD Viewer Pro (per-user, HKCU only).

.DESCRIPTION
Creates ProgIDs, OpenWithProgids entries, Applications, App Paths,
Capabilities, and RegisteredApplications for MDViewerPro.exe.
It never changes the existing default handler for an extension: it only
adds MD Viewer Pro to the "Open with" list and to Windows Default Apps.
Run from the installer (after files are copied) or from the portable ZIP.

.NOTES
PowerShell 5.1 compatible, UTF-8 with BOM. No administrator rights needed.
#>

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$ExePath = Join-Path $ScriptDir "MDViewerPro.exe"
if (-not (Test-Path $ExePath)) {
    Write-Error "MDViewerPro.exe not found at: $ScriptDir"
    exit 1
}
$ExePath = (Resolve-Path $ExePath).Path

$ProgName = "MD Viewer Pro"
$Publisher = "Yuki_Orita"
$Command = "`"$ExePath`" `"%1`""

$ProgIDs = @(
    @{ Name = "MDViewerPro.md";  Desc = "Markdown Document"; Ext = @(".md", ".markdown", ".mdown", ".mkd") },
    @{ Name = "MDViewerPro.txt"; Desc = "Plain Text Document"; Ext = @(".txt") },
    @{ Name = "MDViewerPro.yml"; Desc = "YAML Document"; Ext = @(".yml", ".yaml") }
)

function New-Key([string]$Path) {
    if (-not (Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }
}
function Set-Default([string]$Path, [string]$Value) {
    New-Key $Path
    Set-Item -Path $Path -Value $Value -Force
}
function Set-Value([string]$Path, [string]$Name, $Value, [string]$Type = "String") {
    New-Key $Path
    New-ItemProperty -Path $Path -Name $Name -Value $Value -PropertyType $Type -Force | Out-Null
}

Write-Host "Registering file associations for $ProgName ($ExePath)"

# 1. ProgIDs under HKCU\Software\Classes
foreach ($p in $ProgIDs) {
    $root = "HKCU:\Software\Classes\$($p.Name)"
    Set-Default $root $p.Desc
    Set-Value $root "FriendlyTypeName" $p.Desc
    Set-Default "$root\DefaultIcon" "$ExePath,0"
    Set-Default "$root\shell\open\command" $Command
}

# 2. Add our ProgID to each extension's OpenWithProgids (no default change)
foreach ($p in $ProgIDs) {
    foreach ($ext in $p.Ext) {
        Set-Value "HKCU:\Software\Classes\$ext\OpenWithProgids" $p.Name ""
    }
}

# 3. Applications\MDViewerPro.exe (Open with list)
$app = "HKCU:\Software\Classes\Applications\MDViewerPro.exe"
Set-Default "$app\shell\open\command" $Command
Set-Value $app "SupportedTypes" @(".md", ".markdown", ".mdown", ".mkd", ".txt", ".yml", ".yaml") "MultiString"

# 4. App Paths (Start > Run "MDViewerPro.exe")
$appPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\MDViewerPro.exe"
Set-Default $appPath $ExePath
Set-Value $appPath "Path" $ScriptDir "ExpandString"

# 5. Capabilities (Windows Default Apps)
$cap = "HKCU:\Software\MDViewerPro\Capabilities"
Set-Value $cap "ApplicationName" $ProgName
Set-Value $cap "ApplicationDescription" "Markdown viewer and editor with live preview, PDF export, and theme support."
Set-Value $cap "ApplicationIcon" "$ExePath,0"
Set-Value $cap "ApplicationCompany" $Publisher
foreach ($p in $ProgIDs) {
    foreach ($ext in $p.Ext) {
        Set-Value "$cap\FileAssociations" $ext $p.Name
    }
}
Set-Value "HKCU:\Software\RegisteredApplications" "MDViewerPro" "Software\MDViewerPro\Capabilities"

Write-Host "File associations registered successfully."
exit 0
