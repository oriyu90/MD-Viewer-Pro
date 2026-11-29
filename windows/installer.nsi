; MD Viewer Pro v2.0.0 — NSIS Installer (per-user, no admin)
; Unicode True, MUI2, Japanese + English language selection
; Install location: $LOCALAPPDATA\Programs\MDViewerPro
; Target binary name: MDViewerPro.exe (renamed by package_windows.ps1)

!define PRODUCT_NAME "MD Viewer Pro"
!define PRODUCT_VERSION "${VERSION}"
!define PRODUCT_PUBLISHER "Yuki_Orita"
!define PRODUCT_UNINST_KEY "MDViewerPro"
!define PRODUCT_INSTALL_DIR "$LOCALAPPDATA\Programs\MDViewerPro"
!define PRODUCT_EXE_NAME "MDViewerPro.exe"
!define PRODUCT_REG_KEY "Software\MDViewerPro"
!define PRODUCT_CAPABILITIES_KEY "Software\MDViewerPro\Capabilities"
!define PRODUCT_APPS_KEY "Software\MDViewerPro\Applications"

; Unicode and modern NSIS
Unicode True
RequestExecutionLevel user
InstallDir "${PRODUCT_INSTALL_DIR}"
ShowInstDetails show
ShowUninstDetails show
XPStyle on

; Version info for installer executable (VIProductVersion needs 4 components)
VIProductVersion "${VERSION4}"
VIAddVersionKey "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey "CompanyName" "${PRODUCT_PUBLISHER}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 ${PRODUCT_PUBLISHER}"
VIAddVersionKey "FileVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "ProductVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "FileDescription" "${PRODUCT_NAME} Installer"
VIAddVersionKey "OriginalFilename" "MDViewerPro-Setup.exe"

; MUI2
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

; MUI2 Pages (must come before MUI_LANGUAGE)
!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"

; Welcome page
!insertmacro MUI_PAGE_WELCOME
; License page
!insertmacro MUI_PAGE_LICENSE "${ROOT}\LICENSE"
; Directory page (per-user only)
!insertmacro MUI_PAGE_DIRECTORY
; Components page
!insertmacro MUI_PAGE_COMPONENTS
; Installing page
!insertmacro MUI_PAGE_INSTFILES
; Finish page
!define MUI_FINISHPAGE_RUN "$INSTDIR\${PRODUCT_EXE_NAME}"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

; Languages: Japanese (1041) and English (1033) - MUST be after MUI_PAGE macros
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "English"

; Language strings (Japanese)
LangString LICENSE_TITLE ${LANG_JAPANESE} "ライセンス契約"
LangString LICENSE_TEXT ${LANG_JAPANESE} "以下のライセンス条項をお読みください。同意する場合は「同意する」を選択してインストールを続行してください。"
LangString COMPONENT_MAIN ${LANG_JAPANESE} "本体プログラム (必須)"
LangString COMPONENT_STARTMENU ${LANG_JAPANESE} "スタートメニューへのショートカット作成"
LangString COMPONENT_DESKTOP ${LANG_JAPANESE} "デスクトップへのショートカット作成"
LangString COMPONENT_ASSOC ${LANG_JAPANESE} "ファイル関連付けと「既定のアプリ」への登録 (推奨)"
LangString COMPONENT_ASSOC_DESC ${LANG_JAPANESE} ".md .markdown .mdown .mkd .txt .yml .yaml をこのアプリで開けるようにします。既定のアプリとして強制設定はしません（Windows の仕様でユーザーが選択します）。"
LangString INSTDIR_INVALID ${LANG_JAPANESE} "インストール先が無効です。"
LangString UNINST_CONFIRM ${LANG_JAPANESE} "${PRODUCT_NAME} をアンインストールしますか？$\n設定ファイル (%APPDATA%\MDViewerPro) は保持されます。"
LangString UNINST_RUNNING ${LANG_JAPANESE} "${PRODUCT_NAME} が実行中です。終了してからアンインストールしてください。"
LangString UNINST_SUCCESS ${LANG_JAPANESE} "アンインストールが完了しました。"
LangString UNINST_FAILED ${LANG_JAPANESE} "アンインストール中にエラーが発生しました。"
LangString RUN_ASSOC_SCRIPT ${LANG_JAPANESE} "ファイル関連付けを登録しています..."
LangString RUN_UNASSOC_SCRIPT ${LANG_JAPANESE} "ファイル関連付けを削除しています..."
LangString WEBVIEW2_MISSING ${LANG_JAPANESE} "WebView2 Runtime (Evergreen) が見つかりませんでした。$\n$\nWindows 10 では本アプリの実行に「Microsoft Edge WebView2 Runtime (Evergreen)」が必要です。公式サイトからインストールしてください。$\nhttps://developer.microsoft.com/microsoft-edge/webview2/"

; Language strings (English)
LangString LICENSE_TITLE ${LANG_ENGLISH} "License Agreement"
LangString LICENSE_TEXT ${LANG_ENGLISH} "Please read the license terms below. Click 'I Agree' to continue installation."
LangString COMPONENT_MAIN ${LANG_ENGLISH} "Main Program (Required)"
LangString COMPONENT_STARTMENU ${LANG_ENGLISH} "Create Start Menu shortcut"
LangString COMPONENT_DESKTOP ${LANG_ENGLISH} "Create Desktop shortcut"
LangString COMPONENT_ASSOC ${LANG_ENGLISH} "File associations & Default Apps registration (Recommended)"
LangString COMPONENT_ASSOC_DESC ${LANG_ENGLISH} "Register .md .markdown .mdown .mkd .txt .yml .yaml to open with this app. Does not force as default app (Windows requires user choice)."
LangString INSTDIR_INVALID ${LANG_ENGLISH} "Invalid installation directory."
LangString UNINST_CONFIRM ${LANG_ENGLISH} "Uninstall ${PRODUCT_NAME}?$\nSettings (%APPDATA%\MDViewerPro) will be kept."
LangString UNINST_RUNNING ${LANG_ENGLISH} "${PRODUCT_NAME} is running. Please close it before uninstalling."
LangString UNINST_SUCCESS ${LANG_ENGLISH} "Uninstallation completed."
LangString UNINST_FAILED ${LANG_ENGLISH} "Uninstallation failed."
LangString RUN_ASSOC_SCRIPT ${LANG_ENGLISH} "Registering file associations..."
LangString RUN_UNASSOC_SCRIPT ${LANG_ENGLISH} "Removing file associations..."
LangString WEBVIEW2_MISSING ${LANG_ENGLISH} "WebView2 Runtime (Evergreen) was not found.$\n$\nOn Windows 10 this app requires the Microsoft Edge WebView2 Runtime (Evergreen). Please install it from the official site.$\nhttps://developer.microsoft.com/microsoft-edge/webview2/"

; Components
Section "!$(COMPONENT_MAIN)" SEC_MAIN
  SectionIn RO
  ; Main executable and support files
  SetOutPath "$INSTDIR"
  File "${STAGE}\MDViewerPro.exe"
  File "${STAGE}\LICENSE"
  File "${STAGE}\THIRD_PARTY_NOTICES.md"
  File "${STAGE}\FIRST_LAUNCH_WINDOWS.txt"
  File "${STAGE}\register_assoc.ps1"
  File "${STAGE}\unregister_assoc.ps1"
  File "${STAGE}\README.md"

  ; Write uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; ARPN registration (HKCU)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "DisplayIcon" "$INSTDIR\${PRODUCT_EXE_NAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "URLInfoAbout" "https://studio-rizi.pages.dev/projects/md-viewer-pro/"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "NoRepair" 1
  ; EstimatedSize in KB (standard FileFunc macro)
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}" "EstimatedSize" $0
SectionEnd

Section "$(COMPONENT_STARTMENU)" SEC_STARTMENU
  CreateDirectory "$SMPROGRAMS\MD Viewer Pro"
  CreateShortcut "$SMPROGRAMS\MD Viewer Pro\MD Viewer Pro.lnk" "$INSTDIR\${PRODUCT_EXE_NAME}" "" "$INSTDIR\${PRODUCT_EXE_NAME}" 0
  CreateShortcut "$SMPROGRAMS\MD Viewer Pro\Uninstall.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\${PRODUCT_EXE_NAME}" 0
SectionEnd

Section "$(COMPONENT_DESKTOP)" SEC_DESKTOP
  CreateShortcut "$DESKTOP\MD Viewer Pro.lnk" "$INSTDIR\${PRODUCT_EXE_NAME}" "" "$INSTDIR\${PRODUCT_EXE_NAME}" 0
SectionEnd

Section "$(COMPONENT_ASSOC)" SEC_ASSOC
  ; Run register_assoc.ps1 to set up HKCU file associations
  ; We use PowerShell -ExecutionPolicy Bypass -File
  ; The script is installed to $INSTDIR, run it from there
  DetailPrint "$(RUN_ASSOC_SCRIPT)"
  ExecWait 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\register_assoc.ps1"'
SectionEnd

; Uninstaller
Section "Uninstall"
  ; Kill running process (ignore failure)
  DetailPrint "Checking for running processes..."
  nsExec::Exec 'taskkill /F /IM ${PRODUCT_EXE_NAME}'
  Pop $0

  ; Remove file associations (only if pointing to our exe)
  DetailPrint "$(RUN_UNASSOC_SCRIPT)"
  ExecWait 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\unregister_assoc.ps1"'

  ; Remove Start Menu shortcuts
  Delete "$SMPROGRAMS\MD Viewer Pro\MD Viewer Pro.lnk"
  Delete "$SMPROGRAMS\MD Viewer Pro\Uninstall.lnk"
  RMDir "$SMPROGRAMS\MD Viewer Pro"

  ; Remove Desktop shortcut
  Delete "$DESKTOP\MD Viewer Pro.lnk"

  ; Remove installed files
  Delete "$INSTDIR\MDViewerPro.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\FIRST_LAUNCH_WINDOWS.txt"
  Delete "$INSTDIR\register_assoc.ps1"
  Delete "$INSTDIR\unregister_assoc.ps1"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\uninstall.exe"

  ; Remove ARPN registration (only our key)
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_UNINST_KEY}"

  ; Remove our registry keys (ProgIDs, Capabilities, Applications, App Paths, OpenWithProgids)
  DeleteRegKey HKCU "Software\Classes\MDViewerPro.md"
  DeleteRegKey HKCU "Software\Classes\MDViewerPro.txt"
  DeleteRegKey HKCU "Software\Classes\MDViewerPro.yml"
  DeleteRegKey HKCU "Software\Classes\Applications\MDViewerPro.exe"
  DeleteRegKey HKCU "Software\MDViewerPro"
  ; Remove our value from RegisteredApplications (not the whole key)
  DeleteRegValue HKCU "Software\RegisteredApplications" "MDViewerPro"

  ; Remove install directory
  RMDir "$INSTDIR"

  IfSilent uninst_done
  MessageBox MB_OK|MB_ICONINFORMATION "$(UNINST_SUCCESS)"
  uninst_done:
SectionEnd

; Uninstaller init: restore the language chosen at install time
Function un.onInit
  ReadRegStr $0 HKCU "Software\${PRODUCT_UNINST_KEY}" "InstallLanguage"
  StrCmp $0 "" +2
  StrCpy $LANGUAGE $0
FunctionEnd

; Installer init: per-user paths, language prompt, payload sanity check
Function .onInit
  ; Language selection dialog (silently skipped for /S)
  !insertmacro MUI_LANGDLL_DISPLAY
  WriteRegStr HKCU "Software\${PRODUCT_UNINST_KEY}" "InstallLanguage" "$LANGUAGE"

  IfFileExists "${STAGE}\MDViewerPro.exe" payload_ok
    MessageBox MB_OK|MB_ICONSTOP "Error: payload not found.$\nExpected: ${STAGE}\MDViewerPro.exe"
    Abort
  payload_ok:

  ; WebView2 Runtime (Evergreen) の有無を確認する（未導入でも続行できる）
  ${IfNot} ${Silent}
    Call CheckWebView2Runtime
  ${EndIf}
FunctionEnd

; WebView2 Evergreen ランタイムを EdgeUpdate の登録情報から検出する。
Function CheckWebView2Runtime
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}
  ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}
  MessageBox MB_OK|MB_ICONEXCLAMATION "$(WEBVIEW2_MISSING)"
FunctionEnd

; Output file
OutFile "${OUTFILE}"