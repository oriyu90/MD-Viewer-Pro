<#
.SYNOPSIS
Build and package MD Viewer Pro for Windows (NSIS installer + portable ZIP).

.DESCRIPTION
- Reads version from apps/desktop/tauri.conf.json
- Builds release binary with cargo (unless -SkipBuild)
- Stages payload to dist-win\payload\
- Creates portable ZIP at dist-win\MDViewerPro-<ver>-win64-portable.zip
- Compiles NSIS installer at dist-win\MDViewerPro-<ver>-win64-Setup.exe
- Generates SHA256 for both artifacts
- Idempotent, strict error handling

.PARAMETER Version
Override version (default: read from tauri.conf.json)

.PARAMETER SkipBuild
Skip cargo build (use existing target/release/md-viewer-pro.exe)

.PARAMETER SkipInstaller
Skip NSIS compilation (payload + portable ZIP only)

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -SkipBuild

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -Version "2.0.1"
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [switch]$SkipBuild,
    [switch]$SkipInstaller
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

# --- Resolve paths ---
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$Root = Split-Path -Parent $ScriptDir
$DesktopDir = Join-Path $Root "apps\desktop"
$TauriConf = Join-Path $DesktopDir "tauri.conf.json"
$IconPath = Join-Path $DesktopDir "icons\icon.ico"
$LicensePath = Join-Path $Root "LICENSE"
$ThirdPartyPath = Join-Path $Root "THIRD_PARTY_NOTICES.md"
$WindowsDir = Join-Path $Root "windows"
$DistWin = Join-Path $Root "dist-win"
$PayloadDir = Join-Path $DistWin "payload"
$PortableDir = Join-Path $DistWin "portable\MDViewerPro"

Write-Host "=== MD Viewer Pro Windows Packaging ==="
Write-Host "Root: $Root"

# --- Read version from tauri.conf.json if not provided ---
if (-not $Version) {
    if (-not (Test-Path $TauriConf)) {
        Write-Error "tauri.conf.json not found at $TauriConf"
        exit 1
    }
    $json = Get-Content $TauriConf -Raw | ConvertFrom-Json
    $Version = $json.version
    if (-not $Version) {
        Write-Error "Could not read version from tauri.conf.json"
        exit 1
    }
    Write-Host "Version from tauri.conf.json: $Version"
} else {
    Write-Host "Version overridden: $Version"
}

# Validate version format (semver-ish)
if ($Version -notmatch '^\d+\.\d+\.\d+(-.+)?$') {
    Write-Warning "Version '$Version' does not look like semver (major.minor.patch[-suffix])"
}

# --- Output file names ---
$BaseName = "MDViewerPro-$Version-win64"
$SetupExe = Join-Path $DistWin "$BaseName-Setup.exe"
$PortableZip = Join-Path $DistWin "$BaseName-portable.zip"

# NSIS VIProductVersion needs exactly four numeric components
$numeric = ($Version -replace '[^0-9.].*$', '')
$parts = @($numeric.Split('.') | Where-Object { $_ -ne '' })
while ($parts.Count -lt 4) { $parts += '0' }
$Version4 = ($parts[0..3] -join '.')

# --- Find cargo ---
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $CargoBin)) {
    # Try PATH
    $CargoBin = "cargo"
}
Write-Host "Using cargo: $CargoBin"

# --- Find makensis ---
$MakensisPath = "C:\Program Files (x86)\NSIS\makensis.exe"
if (-not (Test-Path $MakensisPath)) {
    $MakensisPath = "makensis" # Try PATH
}
# Verify makensis exists
try {
    $makensisVersion = & $MakensisPath /VERSION 2>&1 | Select-Object -First 1
    Write-Host "Using makensis: $MakensisPath ($makensisVersion)"
} catch {
    Write-Error "makensis not found. Install NSIS 3 to 'C:\Program Files (x86)\NSIS\' or add to PATH."
    exit 1
}

# --- Cargo target directory ---
$CargoTargetDir = $env:CARGO_TARGET_DIR
if (-not $CargoTargetDir) {
    $CargoTargetDir = Join-Path $Root "target"
}
$ReleaseExe = Join-Path $CargoTargetDir "release\md-viewer-pro.exe"
Write-Host "Cargo target dir: $CargoTargetDir"
Write-Host "Expected release exe: $ReleaseExe"

# --- Prepend cargo bin to PATH ---
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# --- Build step ---
if (-not $SkipBuild) {
    Write-Host "`n=== Building release binary ==="
    Push-Location $Root
    try {
        & $CargoBin build --release -p md-viewer-pro
    } catch {
        Write-Error "cargo build failed"
        exit 1
    } finally {
        Pop-Location
    }
} else {
    Write-Host "`n=== Skipping cargo build (--SkipBuild) ==="
}

if (-not (Test-Path $ReleaseExe)) {
    Write-Error "Release executable not found at $ReleaseExe. Build may have failed or CARGO_TARGET_DIR is different."
    exit 1
}

# --- Clean and create staging directories ---
Write-Host "`n=== Staging payload ==="
if (Test-Path $PayloadDir) { Remove-Item -Recurse -Force $PayloadDir }
if (Test-Path $PortableDir) { Remove-Item -Recurse -Force $PortableDir }
if (Test-Path $PortableZip) { Remove-Item -Force $PortableZip }
New-Item -ItemType Directory -Path $PayloadDir | Out-Null
New-Item -ItemType Directory -Path $PortableDir | Out-Null

# --- Copy files to payload ---
$FilesToStage = @(
    @{ Src = $ReleaseExe;          DstName = "MDViewerPro.exe" },  # Rename!
    @{ Src = $LicensePath;         DstName = "LICENSE" },
    @{ Src = $ThirdPartyPath;      DstName = "THIRD_PARTY_NOTICES.md" },
    @{ Src = Join-Path $WindowsDir "FIRST_LAUNCH_WINDOWS.txt"; DstName = "FIRST_LAUNCH_WINDOWS.txt" },
    @{ Src = Join-Path $WindowsDir "register_assoc.ps1";       DstName = "register_assoc.ps1" },
    @{ Src = Join-Path $WindowsDir "unregister_assoc.ps1";     DstName = "unregister_assoc.ps1" },
    @{ Src = Join-Path $WindowsDir "README.md";                DstName = "README.md" }
)

foreach ($f in $FilesToStage) {
    if (-not (Test-Path $f.Src)) {
        Write-Error "Source file not found: $($f.Src)"
        exit 1
    }
    Copy-Item -Path $f.Src -Destination (Join-Path $PayloadDir $f.DstName) -Force
    Copy-Item -Path $f.Src -Destination (Join-Path $PortableDir $f.DstName) -Force
    Write-Host "  Staged: $($f.DstName)"
}

# Verify payload
if (-not (Test-Path (Join-Path $PayloadDir "MDViewerPro.exe"))) {
    Write-Error "MDViewerPro.exe missing from payload after staging"
    exit 1
}

# --- Create portable ZIP ---
Write-Host "`n=== Creating portable ZIP ==="
# Zip the parent folder so the ZIP contains a top-level "MDViewerPro/" directory
$PortableParent = Split-Path -Parent $PortableDir
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($PortableParent, $PortableZip)
Write-Host "Created: $PortableZip"

# --- Compile NSIS installer ---
if (-not $SkipInstaller) {
    Write-Host "`n=== Compiling NSIS installer ==="
    $NsiScript = Join-Path $WindowsDir "installer.nsi"
    if (-not (Test-Path $NsiScript)) {
        Write-Error "installer.nsi not found at $NsiScript"
        exit 1
    }

    # 注意: PowerShell で配列をそのまま渡すと 1 個の引数に連結されるため、
    # 各オプションを個別に並べて（最後に .nsi のパスを置いて）呼び出す。
    Write-Host "Running: $MakensisPath /DVERSION=$Version /DVERSION4=$Version4 /DSTAGE=$PayloadDir /DOUTFILE=$SetupExe /DROOT=$Root /DICON=$IconPath $NsiScript"
    & $MakensisPath "/DVERSION=$Version" "/DVERSION4=$Version4" "/DSTAGE=$PayloadDir" "/DOUTFILE=$SetupExe" "/DROOT=$Root" "/DICON=$IconPath" $NsiScript
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        Write-Error "makensis failed with exit code $exitCode"
        exit 1
    }
    Write-Host "Created: $SetupExe"
} else {
    Write-Host "`n=== Skipping NSIS compilation (--SkipInstaller) ==="
}

# --- Generate SHA256 ---
Write-Host "`n=== Generating SHA256 checksums ==="
function Write-Sha256 {
    param([string]$FilePath)
    $hash = (Get-FileHash -Path $FilePath -Algorithm SHA256).Hash.ToLower()
    $hashFile = "$FilePath.sha256"
    # Write without newline (lowercase hex only)
    [IO.File]::WriteAllText($hashFile, $hash, [System.Text.Encoding]::ASCII)
    Write-Host "  $($FilePath) -> $hash"
    return $hash
}

$shaSetup = $null
$shaPortable = $null

if (Test-Path $SetupExe) {
    $shaSetup = Write-Sha256 $SetupExe
}
if (Test-Path $PortableZip) {
    $shaPortable = Write-Sha256 $PortableZip
}

# --- Summary ---
Write-Host "`n=== Packaging Complete ==="
Write-Host "Version: $Version"
if ($shaSetup) {
    Write-Host "Installer: $SetupExe"
    Write-Host "  SHA256: $shaSetup"
}
if ($shaPortable) {
    Write-Host "Portable:  $PortableZip"
    Write-Host "  SHA256: $shaPortable"
}
Write-Host "`nDone."

exit 0