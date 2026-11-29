# MD Viewer Pro v2.0.0 — Windows 10/11 (x64)

## 日本語

### 概要

MD Viewer Pro v2.0.0 で **Windows 10/11 (x64) に対応** しました。
macOS版 v2.0.0 と同一コードベース（Rust + Tauri 2 全面書き換え）です。

配布物（同一リリース `v2.0.0` に追加）:
- `MDViewerPro-2.0.0-win64-Setup.exe` — GUIインストーラー（**推奨**）
- `MDViewerPro-2.0.0-win64-portable.zip` — ポータブル版（インストール不要）

macOS版 `MDViewerPro-2.0.0-macOS.dmg` は変更なく同一リリースに併載されています。

### インストーラー版（推奨）

**ファイル**: `MDViewerPro-2.0.0-win64-Setup.exe`

1. ダウンロードして実行（日本語 / English ウィザード）
2. インストール先: `%LOCALAPPDATA%\Programs\MDViewerPro`（現在のユーザーのみ、**管理者権限不要**）
3. スタートメニューに登録（標準）、デスクトップショートカット（任意）
4. `.md` ファイル関連付けはコンポーネントで選択（既定 ON）。**既定のアプリは変更しません**
5. アンインストーラー同梱

**アンインストール**:
- 設定 → アプリ → インストールされているアプリ → MD Viewer Pro → アンインストール
- または コントロール パネル → プログラムと機能
- 設定データ（`%APPDATA%\MDViewerPro`）は**残ります**

### ポータブル版

**ファイル**: `MDViewerPro-2.0.0-win64-portable.zip`

1. 任意のフォルダに展開
2. `MDViewerPro.exe` をダブルクリックで起動

ファイル関連付けが必要な場合のみ、同梱のスクリプトを実行:
- 登録: `windows\register_assoc.ps1`（現在のユーザー・管理者権限不要）
- 解除: `windows\unregister_assoc.ps1`

### ファイル関連付けについて

- **強制しません**。インストーラーで任意選択、または Windows「設定 → 既定のアプリ」（ツールバーの「既定のアプリ設定を開く」からも可能）でユーザーが選択します。
- 関連付けから開いた文書は、起動中の MD Viewer Pro で開かれます（シングルインスタンス・二重起動防止）。

### 署名について

**コード署名されていません**（Authenticode証明書なし）。

- 初回起動時に SmartScreen「WindowsによってPCが保護されました」が出ます。
- アプリ自体は壊れていません。「詳細情報」→「実行」で起動してください。
- ZIP版は展開前に PowerShell で `Unblock-File .\MDViewerPro-2.0.0-win64-portable.zip` を実行すると確実です。
- 「署名済み＝警告が出ない」といった表記はしていません。

### 動作環境

- **OS**: Windows 10 (1809 以降) / Windows 11 (**x64 のみ**)  
  32-bit版 Windows には対応していません（Windows 11 に 32-bit 版は存在しません）
- **WebView2 Runtime (Evergreen) が必須**
  - Windows 11: 標準搭載済み
  - Windows 10: 事前に「Microsoft Edge WebView2 Runtime (Evergreen)」を導入してください。
    未導入の場合、インストーラーがダウンロード先を案内します
    （https://developer.microsoft.com/microsoft-edge/webview2/）
- .NET / VC++ 再頒布可能パッケージは **不要**（Tauri 2 / WebView2 ネイティブ動作）

### 対応機能（Windows）

- MD / TXT / YAML 閲覧・編集、リアルタイムプレビュー
- LaTeX 数式（`$…$` / `$$…$$`）、Mermaid ダイアグラム
- 見出し(TOC)パネル、クリップボードパネル
- テーマ（ライト/ダーク/システム追従）、カスタムフォント（TTF/OTF追加・削除）、テーマ色（アクセントカラー）
- A4文書 / フリー表示、ズーム、印刷
- PDF書き出し（WebView2印刷API）、HTML書き出し
- シングルインスタンス、Explorerで表示、ファイル関連付け起動時の既存ウィンドウ再利用

### 自動更新について

現バージョン (v2.0.0) には **自動更新機能はありません**。
更新は GitHub Releases ページから手動でダウンロード・インストールしてください。

---

### ダウンロード / ダウンロード

| ファイル | SHA256 |
|----------|--------|
| [MDViewerPro-2.0.0-win64-Setup.exe](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-win64-Setup.exe) | 03a4aba5014323b81912c878ba0d5bb7c7dd72b9670bf4313a07eb6b9da6a5c5 |
| [MDViewerPro-2.0.0-win64-portable.zip](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-win64-portable.zip) | c9b96fdf6accb2b009b24c102a3246f33ee7a67d4225a0539248cd73577fba7c |
| [MDViewerPro-2.0.0-macOS.dmg (macOS)](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-macOS.dmg) | 9a26f1ecebdcaa7f8d20371fdff84b3183ed6d32ed44ad0fba003f070c31e731 |

---

## English

### Overview

MD Viewer Pro v2.0.0 adds **Windows 10/11 (x64) support**.
Same codebase as macOS v2.0.0 (complete rewrite in Rust + Tauri 2).

Assets added to the same `v2.0.0` release:
- `MDViewerPro-2.0.0-win64-Setup.exe` — GUI installer (**recommended**)
- `MDViewerPro-2.0.0-win64-portable.zip` — Portable (no install required)

macOS `MDViewerPro-2.0.0-macOS.dmg` remains unchanged in the same release.

### Installer (recommended)

**File**: `MDViewerPro-2.0.0-win64-Setup.exe`

1. Download and run (Japanese / English wizard)
2. Installs to `%LOCALAPPDATA%\Programs\MDViewerPro` (per-user, **no admin rights**)
3. Start Menu entry (default), optional Desktop shortcut
4. `.md` file association registration is **on by default** but never changes your existing default app
5. Uninstaller included

**Uninstall**:
- Settings → Apps → Installed apps → MD Viewer Pro → Uninstall
- Or Control Panel → Programs and Features
- Settings data (`%APPDATA%\MDViewerPro`) is **preserved**

### Portable

**File**: `MDViewerPro-2.0.0-win64-portable.zip`

1. Extract to any folder
2. Double-click `MDViewerPro.exe` to launch

File association (only if desired):
- Register: `windows\register_assoc.ps1` (current user, no admin)
- Unregister: `windows\unregister_assoc.ps1`

### File Associations

- **Never forced**. Optional in installer, or user chooses in Windows Settings → Default Apps (also accessible via toolbar "Open Default Apps Settings").
- Documents opened from association reuse the running MD Viewer Pro (single-instance, no double launch).

### Code Signing

**Not code-signed** (no Authenticode certificate).

- SmartScreen ("Windows protected your PC") appears on first launch.
- App is not damaged. Choose "More info" → "Run anyway".
- For ZIP, run `Unblock-File` before extracting to avoid the warning.
- We do not claim "signed = no warning".

### System Requirements

- **OS**: Windows 10 (1809+) / Windows 11 (**x64 only**)  
  32-bit Windows is not supported (no 32-bit edition of Windows 11 exists)
- **WebView2 Runtime (Evergreen) required**
  - Windows 11: included by default
  - Windows 10: install "Microsoft Edge WebView2 Runtime (Evergreen)" first.
    If it is missing, the installer shows the official download link
    (https://developer.microsoft.com/microsoft-edge/webview2/)
- No .NET / VC++ redistributables required (native Tauri 2 / WebView2)

### Supported Features (Windows)

- MD / TXT / YAML view & edit, live preview
- LaTeX math (`$…$` / `$$…$$`), Mermaid diagrams
- TOC panel, Clipboard panel
- Themes (light/dark/system follow), custom fonts (TTF/OTF add/remove), accent color
- A4 Document / Free view, zoom, print
- PDF export (WebView2 print API), HTML export
- Single instance, reveal in Explorer, association launch reuses existing window

### Auto-Update

v2.0.0 does **not** include auto-update.
Manual download from GitHub Releases.

---

### Download / ダウンロード

| File | SHA256 |
|------|--------|
| [MDViewerPro-2.0.0-win64-Setup.exe](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-win64-Setup.exe) | 03a4aba5014323b81912c878ba0d5bb7c7dd72b9670bf4313a07eb6b9da6a5c5 |
| [MDViewerPro-2.0.0-win64-portable.zip](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-win64-portable.zip) | c9b96fdf6accb2b009b24c102a3246f33ee7a67d4225a0539248cd73577fba7c |
| [MDViewerPro-2.0.0-macOS.dmg (macOS)](https://github.com/oriyu90/MD-Viewer-Pro/releases/download/v2.0.0/MDViewerPro-2.0.0-macOS.dmg) | 9a26f1ecebdcaa7f8d20371fdff84b3183ed6d32ed44ad0fba003f070c31e731 |

