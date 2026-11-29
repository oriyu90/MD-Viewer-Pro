# MD Viewer Pro

A simple and fast Markdown viewer built with Rust and Tauri 2.

**Current version / 現在のバージョン: v2.0.0**
See [RELEASE_NOTES.md](RELEASE_NOTES.md) for what's new.
更新履歴は [RELEASE_NOTES.md](RELEASE_NOTES.md) をご覧ください。

---

## 日本語

### 概要

MD Viewer Pro は、Rust + Tauri 2 で開発された軽量な Markdown ビューアです。
シンプルで直感的なUIにより、Markdownの閲覧・編集・書き出しを快適に行えます。

公式紹介サイト: https://studio-rizi.pages.dev/projects/md-viewer-pro/
（文言は `site/content.json` を編集して `python3 site/build.py` で生成します。
詳しくは [site/README.md](site/README.md) を参照してください）

---

### ダウンロード（Mac）

最新版は以下からダウンロードできます。
https://github.com/oriyu90/MD-Viewer-Pro/releases

#### インストール手順

1. `.dmg` ファイルをダウンロード
2. ファイルを開く
3. **MDViewerPro.app** を Applications フォルダへドラッグ
4. アプリを起動

### ダウンロード（Windows 10/11 64-bit）

Windows版（インストーラー推奨 / ポータブルZIP）は同じリリースページからダウンロードできます。
https://github.com/oriyu90/MD-Viewer-Pro/releases/tag/v2.0.0

ファイル名:
- `MDViewerPro-2.0.0-win64-Setup.exe`（推奨・GUIインストーラー）
- `MDViewerPro-2.0.0-win64-portable.zip`（ポータブル・インストール不要）

#### インストール手順（インストーラー版・推奨）

1. `MDViewerPro-2.0.0-win64-Setup.exe` をダウンロードして実行する
   （日本語 / English 選択・管理者権限不要・現在のユーザーのみ）
2. 画面の案内に従ってインストールする
   （`.md` 関連付けの登録は既定でON。既定のアプリ自体は変更しません。デスクトップショートカットも任意）
3. スタートメニューまたはデスクトップのショートカットから起動する
4. アンインストールは「設定 → アプリ → インストールされているアプリ → MD Viewer Pro → アンインストール」
   または「コントロール パネル → プログラムと機能」から行う

#### 起動手順（ポータブル版・インストール不要）

1. ZIPを任意のフォルダに展開する
2. `MDViewerPro.exe` をダブルクリックで起動する

標準のアプリに設定するには、`.md`ファイルを右クリック→「プログラムから開く」で
MDViewerPro.exeを選び「常時このアプリを使って開く」にチェックします。
`windows\register_assoc.ps1` を実行すると現在のユーザーの関連付けを
登録できます（管理者権限不要。解除は `unregister_assoc.ps1`）。
関連付けから開いた文書は、起動中のMD Viewer Proで開かれます（二重起動防止）。

32-bit版Windowsには対応していません。
Windows 11に32-bit版は存在しないため、対象はWindows 10/11 64-bitです。
ZIP / インストール先の `FIRST_LAUNCH_WINDOWS.txt` に同じ手順（日英）を入れています。

---

### 動作環境（Windows）

- OS: Windows 10 (1809 以降) / Windows 11 (x64)
- WebView2 Runtime (Evergreen) が必要です
  - Windows 11 には標準搭載済み
  - Windows 10 では事前に「Microsoft Edge WebView2 Runtime (Evergreen)」を導入してください。
    未導入の場合、インストーラーがダウンロード先を案内します。
    公式: https://developer.microsoft.com/microsoft-edge/webview2/

---

### 初回起動について（Windows）

Windows版は **署名なし配布** のため、初回起動時にSmartScreen
（「WindowsによってPCが保護されました」）が出ることがあります。
アプリ自体は壊れていません。「詳細情報」→「実行」で起動してください。
ZIP版は展開前に PowerShell で `Unblock-File .\MDViewerPro-2.0.0-win64-portable.zip`
を実行してブロック解除しておくと確実です。
ZIP / インストール先の `FIRST_LAUNCH_WINDOWS.txt` に同じ手順（日英）を入れています。

---

### アンインストールと設定データ

- アンインストール: 「設定 → アプリ → インストールされているアプリ → MD Viewer Pro → アンインストール」
  または「コントロール パネル → プログラムと機能」から行えます。
- 設定データ（テーマ、フォント、クリップボード履歴、ウィンドウ状態等）は
  `%APPDATA%\MDViewerPro` に保存され、アンインストール後も **残ります**。
- 再インストール時は同じ設定で復帰します。

---

### 署名について

本アプリは **コード署名されていません**（Authenticode証明書なし）。
SmartScreenの警告が出るのはそのためです。「詳細情報」→「実行」で起動してください。
「署名済み＝警告が出ない」といった表記はしていません。

---

### 自動更新について

現バージョン (v2.0.0) には **自動更新機能はありません**。
更新は GitHub Releases ページから手動でダウンロード・インストールしてください。

---

### 機能

| 機能 | 説明 |
|------|------|
| 閲覧モード | Markdown をきれいにレンダリング |
| MD編集 | レンダリング形式のまま直接編集 |
| TXT編集 | 左エディタ + 右リアルタイムプレビュー（編集行を自動ハイライト・追従スクロール） |
| 見出し(TOC)パネル | 見出し一覧を表示し、クリックでジャンプ（**標準でオン**） |
| LaTeX 数式 | `$…$` / `$$…$$` の数式を組版して表示 |
| Mermaid ダイアグラム | ` ```mermaid ` フェンスをフローチャート・グラフ等として描画（オフライン同梱） |
| YAML 対応 | フロントマターをメタ情報として表示、`.yml`/`.yaml` も閲覧可 |
| A4文書 / フリー | 印刷向けA4レイアウト・余白設定 / 画面幅追従のフリー表示 |
| 詳細設定 | フォント・言語・テーマ・テーマ色・表示設定の変更（日本語 / 英語 / ドイツ語 / フランス語 / 中国語） |
| フォント追加 | TTF/OTF を取り込んで本文フォントに追加（削除も可） |
| テーマ色 | 詳細設定でリンク・見出し・ボタンの強調色を変更（プリセット＋カスタム） |
| クリップボード | 右側パネルに定型文を保存。押すとコピー、左下の小さな削除で整理（プレーンテキスト固定） |
| プラグインテーマ | `%APPDATA%\MDViewerPro\themes/` にJSONを配置してテーマ追加 |
| PDF/HTML書き出し | WebView2印刷API経由でPDF、HTML書き出し |
| 印刷 | システム印刷ダイアログから印刷 |
| シングルインスタンス | 二重起動せず、既存ウィンドウで開く |
| Explorerで表示 | ファイルをエクスプローラーで開く |
| システム テーマ追従 | Windowsのライト/ダークモードに自動追従 |

---

### Windows 版の特記事項

- **WebView2 Runtime** が必要です（Windows 11は標準搭載、Windows 10は Evergreen ランタイム）
- **インストーラー** は `%LOCALAPPDATA%\Programs\MDViewerPro` へ per-user インストールします（管理者権限不要）
- **ファイル関連付け** は強制しません。インストーラーで任意選択、または Windows「設定 → 既定のアプリ」でユーザーが選択
- **PDF書き出し** は WebView2 の印刷機能を使用します
- **設定保存先**: `%APPDATA%\MDViewerPro`（アンインストール後も保持）
- **署名なし**: SmartScreen警告が出ます。「詳細情報」→「実行」で起動
- **自動更新なし**: GitHub Releases から手動で更新

---

## English

### Overview

MD Viewer Pro is a lightweight Markdown viewer built with Rust and Tauri 2.
It provides fast rendering, editing, and exporting with a clean interface.

Official website: https://studio-rizi.pages.dev/projects/md-viewer-pro/
(edit `site/content.json` and run `python3 site/build.py` to regenerate it —
see [site/README.md](site/README.md))

---

### Download (Mac)

Download the latest version here:
https://github.com/oriyu90/MD-Viewer-Pro/releases

#### Installation

1. Download the `.dmg` file
2. Open it
3. Drag **MDViewerPro.app** into the Applications folder
4. Launch the application

### Download (Windows 10/11 64-bit)

The Windows build (GUI installer recommended / portable ZIP) is on the same releases page.
https://github.com/oriyu90/MD-Viewer-Pro/releases/tag/v2.0.0

Files:
- `MDViewerPro-2.0.0-win64-Setup.exe` (recommended, GUI installer)
- `MDViewerPro-2.0.0-win64-portable.zip` (portable, no install required)

#### Installation (installer, recommended)

1. Download and run `MDViewerPro-2.0.0-win64-Setup.exe`
   (Japanese / English wizard, per-user, no admin rights needed)
2. Follow the wizard (the `.md` association registration is on by default but never changes
   your existing default app; the desktop shortcut is optional)
3. Launch from the Start Menu or Desktop shortcut
4. Uninstall from Settings → Apps → Installed apps → MD Viewer Pro → Uninstall,
   or Control Panel → Programs and Features

#### Launch (portable, no install required)

1. Extract the ZIP to any folder
2. Double-click `MDViewerPro.exe` to launch

To make it the default app, right-click a `.md` file → "Open with",
choose MDViewerPro.exe and check "Always use this app".
Running `windows\register_assoc.ps1` registers the association
for the current user (no admin rights needed; `unregister_assoc.ps1` removes it).
Documents opened from an association reuse the running MD Viewer Pro
(single-instance).

32-bit Windows is not supported.
There is no 32-bit edition of Windows 11, so Windows 10/11 64-bit is required.
The ZIP / install folder contains `FIRST_LAUNCH_WINDOWS.txt` with the same steps (Japanese and English).

---

### System Requirements (Windows)

- OS: Windows 10 (1809 or later) / Windows 11 (x64)
- WebView2 Runtime (Evergreen) is required
  - Included by default on Windows 11
  - On Windows 10, install "Microsoft Edge WebView2 Runtime (Evergreen)" first.
    If it is missing, the installer shows the official download link.
    Official: https://developer.microsoft.com/microsoft-edge/webview2/

---

### First Launch (Windows)

The Windows build is an **unsigned distribution**, so SmartScreen
("Windows protected your PC") may appear on first launch.
The app itself is not damaged. Choose "More info" → "Run anyway".
For the ZIP, unblocking with `Unblock-File` before extracting avoids the warning.
The ZIP / install folder contains `FIRST_LAUNCH_WINDOWS.txt` with the same steps (Japanese and English).

---

### Uninstall and Settings Data

- Uninstall: Settings → Apps → Installed apps → MD Viewer Pro → Uninstall,
  or Control Panel → Programs and Features.
- Settings data (theme, fonts, clipboard history, window state, etc.) is stored in
  `%APPDATA%\MDViewerPro` and **is kept** after uninstall.
- Reinstalling restores the same settings.

---

### Code Signing

This app is **not code-signed** (no Authenticode certificate).
SmartScreen warnings are expected. Choose "More info" → "Run anyway".
We do not claim "signed = no warning".

---

### Auto-Update

v2.0.0 does **not** include an auto-update mechanism.
Please download and install updates manually from the GitHub Releases page.

---

### Features

| Feature | Description |
|---------|-------------|
| View Mode | Clean Markdown rendering |
| MD Editing | Edit directly in rendered format |
| TXT Editing | Split editor with live preview (auto-highlights and scrolls to the edited line) |
| TOC Panel | Headings sidebar, click to jump (**on by default**) |
| LaTeX Math | Typesets `$…$` / `$$…$$` formulas |
| Mermaid Diagrams | Renders ` ```mermaid ` fences as flowcharts, graphs, etc. (bundled, offline) |
| YAML Support | Front matter shown as a metadata panel; opens `.yml`/`.yaml` |
| A4 Document / Free | Print-ready A4 layout with margins / aspect-based free view |
| Advanced Settings | Fonts, language (JA / EN / DE / FR / ZH), themes, accent color |
| Custom Fonts | Add TTF/OTF files as body fonts (and remove them) |
| Accent Color | Change the highlight color for links, headings, and buttons (presets + custom) |
| Clipboard | Save phrases in the right-side panel. Click to copy, delete with confirmation (plain text only) |
| Plugin Themes | Add themes via JSON in `%APPDATA%\MDViewerPro\themes/` |
| PDF / HTML Export | PDF via WebView2 print API, HTML export |
| Print | System print dialog |
| Single Instance | Reuses existing window, no double launch |
| Reveal in Explorer | Opens file location in Explorer |
| System Theme Follow | Automatically follows Windows light/dark mode |

---

### Windows-specific Notes

- **WebView2 Runtime** is required (included on Windows 11; Windows 10 needs Evergreen runtime)
- **Installer** installs per-user to `%LOCALAPPDATA%\Programs\MDViewerPro` (no admin rights)
- **File associations** are never forced. Optional in installer, or user chooses in Windows Settings → Default Apps
- **PDF export** uses WebView2's print functionality
- **Settings location**: `%APPDATA%\MDViewerPro` (persists after uninstall)
- **Unsigned**: SmartScreen warning expected. "More info" → "Run anyway"
- **No auto-update**: Manual download from GitHub Releases

---

## Author

Yuki Orita
LinkedIn: https://www.linkedin.com/in/%E6%82%A0%E5%B8%8C-%E6%8A%97%E7%94%B0-746b84383/

---

## License

MIT License

Copyright (c) 2026 Yuki_Orita

This software is released under the MIT License.
You retain full copyright ownership while allowing others to use, modify, and distribute the software under the license terms.