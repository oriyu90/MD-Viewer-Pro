# Windows Installer & Packaging — Maintainer Notes

This directory contains the custom NSIS installer and related scripts for MD Viewer Pro v2.0.0 (Windows).

## Files

| File | Purpose |
|------|---------|
| `installer.nsi` | NSIS 3 script (Unicode, MUI2, Japanese+English, per-user) |
| `register_assoc.ps1` | Registers HKCU file associations (ProgIDs, OpenWith, Capabilities) |
| `unregister_assoc.ps1` | Removes only associations pointing to this exe |
| `FIRST_LAUNCH_WINDOWS.txt` | User guide (Japanese + English), bundled in installer & portable ZIP |
| `README.md` | This file |

## Build & Packaging

The canonical build script is **`scripts/package_windows.ps1`** (at repo root).

```powershell
# Full build (cargo + installer + portable ZIP + SHA256)
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1

# Skip cargo build (use existing target/release)
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -SkipBuild

# Skip NSIS compiler (payload + portable ZIP only)
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -SkipInstaller
```

### Prerequisites

- Rust toolchain (MSVC, `rustup default stable-x86_64-pc-windows-msvc`)
- WebView2 Runtime (Windows 11 built-in; Windows 10: install the Evergreen runtime first)
- NSIS 3 (installed to `C:\Program Files (x86)\NSIS\makensis.exe` or in PATH)
- PowerShell 5.1+ (built into Windows 10/11)

### Outputs

```
dist-win/
├── MDViewerPro-<version>-win64-Setup.exe      # NSIS installer
├── MDViewerPro-<version>-win64-Setup.exe.sha256
├── MDViewerPro-<version>-win64-portable.zip   # Portable ZIP (with top-level folder)
└── MDViewerPro-<version>-win64-portable.zip.sha256
```

SHA256 files contain lowercase hex, no newline.

## Registry Layout (HKCU only — no admin)

### Uninstall / ARPN (Add/Remove Programs)
```
HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\MDViewerPro
  DisplayName        = "MD Viewer Pro"
  DisplayVersion     = "2.0.0"
  Publisher          = "Yuki_Orita"
  DisplayIcon        = "<installdir>\MDViewerPro.exe"
  InstallLocation    = "<installdir>"
  UninstallString    = "<installdir>\uninstall.exe"
  QuietUninstallString = "<installdir>\uninstall.exe /S"
  URLInfoAbout       = "https://studio-rizi.pages.dev/projects/md-viewer-pro/"
  NoModify           = 1
  NoRepair           = 1
  EstimatedSize      = <size in KB>
```

### ProgIDs (File Associations)
```
HKCU\Software\Classes\MDViewerPro.md
  (default)          = "Markdown Document"
  DefaultIcon        = "<exepath>,0"
  shell\open\command = "<exepath> \"%1\""

HKCU\Software\Classes\MDViewerPro.txt
  (default)          = "Plain Text Document"
  DefaultIcon        = "<exepath>,0"
  shell\open\command = "<exepath> \"%1\""

HKCU\Software\Classes\MDViewerPro.yml
  (default)          = "YAML Document"
  DefaultIcon        = "<exepath>,0"
  shell\open\command = "<exepath> \"%1\""
```

### Extension Mappings (only set if empty or already ours)
```
HKCU\Software\Classes\.md          (default) = "MDViewerPro.md"
HKCU\Software\Classes\.markdown    (default) = "MDViewerPro.md"
HKCU\Software\Classes\.mdown       (default) = "MDViewerPro.md"
HKCU\Software\Classes\.mkd         (default) = "MDViewerPro.md"
HKCU\Software\Classes\.txt         (default) = "MDViewerPro.txt"
HKCU\Software\Classes\.yml         (default) = "MDViewerPro.yml"
HKCU\Software\Classes\.yaml        (default) = "MDViewerPro.yml"
```

### OpenWithProgids (per extension)
```
HKCU\Software\Classes\.md\OpenWithProgids
  MDViewerPro.md = ""
... (same for each extension with its ProgID)
```

### Applications (Open With list)
```
HKCU\Software\Classes\Applications\MDViewerPro.exe
  shell\open\command (default) = "<exepath> \"%1\""
  SupportedTypes = ".md", ".markdown", ".mdown", ".mkd", ".txt", ".yml", ".yaml"
```

### App Paths (Start > Run support)
```
HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\MDViewerPro.exe
  (default) = "<exepath>"
  Path      = "<installdir>"
```

### Capabilities (Default Apps registration)
```
HKCU\Software\MDViewerPro\Capabilities
  ApplicationName        = "MD Viewer Pro"
  ApplicationDescription = "Markdown viewer and editor with live preview, PDF export, and theme support."
  ApplicationIcon        = "<exepath>,0"
  ApplicationCompany     = "Yuki_Orita"
  FileAssociations
    .md          = "MDViewerPro.md"
    .markdown    = "MDViewerPro.md"
    .mdown       = "MDViewerPro.md"
    .mkd         = "MDViewerPro.md"
    .txt         = "MDViewerPro.txt"
    .yml         = "MDViewerPro.yml"
    .yaml        = "MDViewerPro.yml"
```

### RegisteredApplications
```
HKCU\Software\RegisteredApplications
  MDViewerPro = "Software\MDViewerPro\Capabilities"
```

## Uninstaller Behavior

- Runs `taskkill /F /IM MDViewerPro.exe` (ignores failure)
- Executes `unregister_assoc.ps1` (removes only keys pointing to this exe)
- Deletes Start Menu folder (`$SMPROGRAMS\MD Viewer Pro`)
- Deletes Desktop shortcut (`$DESKTOP\MD Viewer Pro.lnk`)
- Deletes all files in `$INSTDIR`
- Deletes ARPN key `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\MDViewerPro`
- Deletes ProgID keys, Applications key, Capabilities key, App Paths key
- Removes `MDViewerPro` value from `HKCU\Software\RegisteredApplications`
- **Preserves** `%APPDATA%\MDViewerPro` (settings, clipboard, themes, fonts)
- Supports silent mode: `uninstall.exe /S`

## Signing Status

**UNSIGNED** — The installer and executable are NOT Authenticode signed.
- SmartScreen will show "Windows protected your PC" on first run
- Users must click "More info" → "Run anyway"
- Do NOT claim "signed" or "verified publisher" in any documentation
- This is by design (no Developer ID / EV certificate purchased)
- See `common-rules-document/MD-Viewer-Pro.md` rule 8

## Verification Checklist (Post-Build)

1. **Installer runs** → language dialog → license → dir → components → install → finish
2. **Installed files** exist in `%LOCALAPPDATA%\Programs\MDViewerPro\`
3. **ARPN entry** appears in Settings > Apps > Installed apps AND Control Panel > Programs
4. **Start Menu** shortcuts created (MD Viewer Pro, Uninstall)
5. **Desktop** shortcut created (if selected)
6. **File associations** work: double-click `.md` → opens in MD Viewer Pro
7. **Open With** list shows "MD Viewer Pro" for registered extensions
8. **Default Apps** page lists "MD Viewer Pro" as candidate
9. **Single instance**: launch twice → only one process, second forwards args
10. **Settings persist** at `%APPDATA%\MDViewerPro\settings.json`
11. **Uninstall** (UI or `/S`) → files & registry keys gone, settings folder remains
12. **Portable ZIP** extracts → `MDViewerPro.exe` runs → `register_assoc.ps1` works
13. **SHA256** files match `Get-FileHash -Algorithm SHA256 <file>`

## NSIS Compile-Time Defines (passed by package_windows.ps1)

| Define | Value | Source |
|--------|-------|--------|
| `/DVERSION` | `2.0.0` | `tauri.conf.json` |
| `/DSTAGE` | `dist-win\payload` | staging dir |
| `/DOUTFILE` | `dist-win\MDViewerPro-2.0.0-win64-Setup.exe` | output path |
| `/DROOT` | `<repo-root>` | script resolves |
| `/DICON` | `apps\desktop\icons\icon.ico` | default |

## Updating for New Version

1. Update version in `apps/desktop/tauri.conf.json` (package_windows.ps1 reads it)
2. Run `scripts/package_windows.ps1`
3. Verify outputs and SHA256
4. Update `docs/BUILD_CROSS_PLATFORM.md` if process changes
5. Update release notes and website

## Troubleshooting

| Issue | Cause | Fix |
|-------|-------|-----|
| `makensis` not found | NSIS not installed or not in PATH | Install NSIS 3 to default location or add to PATH |
| `cargo` not found | Rust not in PATH | Restart shell after `rustup`, or add `%USERPROFILE%\.cargo\bin` |
| SmartScreen blocks | Unsigned | Expected. Document "More info → Run anyway" |
| Associations not working | UserChoice protection | User must select in Default Apps; we only register as candidate |
| Portable `register_assoc.ps1` fails | Execution policy | Right-click → "Run with PowerShell" or `Set-ExecutionPolicy Bypass` |
| PDF export fails | Old WebView2 | Update WebView2 Runtime (Evergreen) |
| Installer shows "Stage directory not found" | `package_windows.ps1` not run | Run packaging script first to create payload |