# Release Notes / 更新履歴

## v2.0.0 (2026-11-29)

### 日本語

#### Windows版 v2.0.0 を追加

- **Rust + Tauri 2 への全面書き換え** 完了。macOS版 v2.0.0 と同一コードベース。
- Windows 10/11 (x64) 向け配布物を同一リリース (v2.0.0) に追加:
  - `MDViewerPro-2.0.0-win64-Setup.exe`（GUIインストーラー・推奨）
    - 日本語/English ウィザード、per-user インストール (`%LOCALAPPDATA%\Programs\MDViewerPro`)
    - 管理者権限不要、スタートメニュー登録（標準）、デスクトップショートカット（任意）
    - `.md` 関連付けの登録は既定 ON（ただし既定のアプリは変更しません）、アンインストーラー同梱
  - `MDViewerPro-2.0.0-win64-portable.zip`（ポータブル・インストール不要）
    - 展開して `MDViewerPro.exe` を実行
    - 関連付けが必要な場合のみ `windows\register_assoc.ps1` / `unregister_assoc.ps1` を実行
- 対応機能（Windows）:
  - MD/TXT/YAML 閲覧・編集、リアルタイムプレビュー
  - LaTeX 数式、Mermaid ダイアグラム、目次(TOC)パネル
  - テーマ・カスタムフォント・テーマ色（アクセントカラー）
  - クリップボードパネル、A4文書/フリー表示、ズーム
  - PDF書き出し (WebView2印刷)、HTML書き出し、印刷
  - シングルインスタンス、Explorerで表示、システム ライト/ダークテーマ追従
- **動作要件**: Windows 10 (1809以降) / Windows 11 x64、**WebView2 Evergreen Runtime 必須**
  - Windows 11 は標準搭載。Windows 10 は事前に Evergreen ランタイムを導入してください
    （未導入の場合、インストーラーがダウンロード先を案内します）
- **署名なし配布**: Authenticode証明書なし。SmartScreen（「WindowsによってPCが保護されました」）が出ます。
  「詳細情報」→「実行」で起動してください。ZIP版は `Unblock-File` でブロック解除推奨。
- **自動更新なし**: 更新は GitHub Releases ページから手動で。
- アンインストール: 「設定 → アプリ → インストールされているアプリ」または「コントロール パネル → プログラムと機能」。
  設定 (`%APPDATA%\MDViewerPro`) は残る。
- macOS版 v2.0.0 (DMG) は変更なく同一リリースに併載されています。

#### macOS版 v2.0.0 (Apple Silicon)

- Rust + Tauri 2 への全面書き換え完了。
- 既存機能のすべてを維持（閲覧/MD編集/TXT編集、LaTeX、Mermaid、YAML、A4/フリー、テーマ、フォント、クリップボード、PDF/HTML書き出し等）。
- ad-hoc署名・未公証。初回起動は README「初回起動について」の手順（`xattr -cr`）で。

### English

#### Windows v2.0.0 added

- **Complete rewrite in Rust + Tauri 2**. Same codebase as macOS v2.0.0.
- Windows 10/11 (x64) assets added to the same v2.0.0 release:
  - `MDViewerPro-2.0.0-win64-Setup.exe` (GUI installer, recommended)
    - Japanese/English wizard, per-user install to `%LOCALAPPDATA%\Programs\MDViewerPro`
    - No admin rights, Start Menu (default), optional desktop shortcut
    - `.md` file association registration is on by default (it never changes your existing default app), uninstaller included
  - `MDViewerPro-2.0.0-win64-portable.zip` (portable, no install required)
    - Extract and run `MDViewerPro.exe`
    - Run `windows\register_assoc.ps1` / `unregister_assoc.ps1` only if you want Open-with integration
- Supported features (Windows):
  - MD/TXT/YAML view & edit, live preview
  - LaTeX math, Mermaid diagrams, TOC panel
  - Themes, custom fonts, accent color
  - Clipboard panel, A4/Free page, zoom
  - PDF export (WebView2 print), HTML export, print
  - Single instance, reveal in Explorer, system light/dark theme follow
- **Requirements**: Windows 10 (1809+) / Windows 11 x64, **WebView2 Evergreen Runtime required**
  - Included on Windows 11; on Windows 10 install the Evergreen runtime first
    (the installer shows the official download link if it is missing)
- **Unsigned distribution**: No Authenticode certificate. SmartScreen ("Windows protected your PC") appears.
  Choose "More info" → "Run anyway". For ZIP, run `Unblock-File` before extracting.
- **No auto-update**: Manual download from GitHub Releases.
- Uninstall: Settings → Apps → Installed apps, or Control Panel → Programs and Features.
  Settings in `%APPDATA%\MDViewerPro` are preserved.
- macOS v2.0.0 (DMG) remains unchanged in the same release.

#### macOS v2.0.0 (Apple Silicon)

- Complete rewrite in Rust + Tauri 2.
- All existing features preserved.
- Ad-hoc signed, not notarized. First launch requires `xattr -cr` (see README "First Launch").

---

## v26.4.0 — 標準アプリ対応・TXT 保存の維持・ツールバー縦幅（β4.0）

- **標準アプリ**: Info.plist の書類型を Markdown（Owner/Editor）/ Plain Text（Alternate/Editor）/ YAML（Alternate/Viewer）に分割し、`net.daringfireball.markdown` の UTI を宣言。Finder・`open`・ダブルクリックで確実に開くよう、起動直後に届くパスを UI 準備完了まで保持してから流す（β3.0 までは取りこぼしていた）。Dock 再クリックで前面化、既存インスタンスへの転送も前面化する。
- **TXT 保存**: `.txt` を開いて書式ツールバーを使わなければ、保存も `.txt` のまま。Markdown 記法を追加した場合だけ `.md` への変換を確認する。
- **ツールバー縦幅**: 従来の 0.9 倍を基準に、ウィンドウ縦幅に応じて 1.0〜0.8 倍。幅の段階変化は 180ms で滑らかに補間する。
- **多言語**: i18n を 186 キーに拡充し、画面に残っていた未翻訳の日本語を解消。
- 検証: 単体テスト 34 件 / clippy 警告 0 / 実 WebView セルフテスト（6 サイズの高さ実測）。

## v26.2.0 — MD編集 / TXT編集 の分離

v1.5.3 と同じ 3 モード構成に戻した版。

- **MD編集**: プレビューを直接編集（contenteditable）。書式ボタンは DOM に適用
- **TXT編集**: 左ソース + 右プレビュー（従来どおり）
- 保存・モード切替時は**変更ブロックだけ**を Markdown に戻して原文へ反映
  - comrak の sourcepos で行範囲を特定し、Turndown(GFM) で変換
  - 数式は KaTeX の annotation から TeX を復元、Mermaid はフェンスに戻す
  - 未編集ブロックはそのまま保持（全文の書き換えをしない）
- ツールバーに 3 モードを表示（閲覧 / MD編集 / TXT編集）

v26.1.1 — v1.5.3 デザイン整合

UI を v1.5.3 の見た目に寄せた版。旧版の紹介動画から実画面を抽出し、配色・寸法・操作感を比較して調整。

- ツールバーを 72px のフラットなテキストバーに変更（角丸ボタン・青い主要ボタンを廃止）
- グループ間の縦区切り線、選択項目は灰色のブロック表示（v1.5.3 と同じ）
- スケールはセレクトからスライダー + % 表示に変更
- 書式ツールバーを 52px のフラット表示に統一
- エディタの行番号を廃止（v1.5.3 の TXT編集と同じ）
- 目次パネルは編集時のみ表示（閲覧時は全幅表示）
- ウィンドウタイトルに文書名を表示

v26.1.0 — 機能完成版（pre-release）

v26.0.1 で未実装だった機能を補完し、UI を実機スナップショットで検査した版。

### 追加・改善

- **PDF 直接書き出し**: A4 縦/横、余白（mm）、テーマ（アプリ/ダーク/ライト/プラグイン）、画像有無を指定し、A4 ページに分割して 1 つの PDF に保存（WKWebView の矩形キャプチャ + lopdf 結合）
- **プラグインテーマ**: `~/.mdviewer/themes/*.json` のパレットを全面適用（必須キー検証、背景輝度で dark 判定）
- **起動ダイアログ**: ファイルを開く / 新規作成 / 説明 / 言語選択。ファイル引数がある場合は非表示
- **複数ウィンドウ**: 新規ウィンドウ（`Cmd+Shift+N`）。ウィンドウごとに文書状態を保持
- **Google Drive / OneDrive**: メニューから各サービスのアップロード画面を開く（旧版と同じ挙動）
- **編集の追従スクロール**: エディタのスクロール位置に合わせてプレビューが追従（設定で ON/OFF）
- **フォント削除 UI**、**テーマ一覧の動的更新**
- **Windows / Linux の CI**（GitHub Actions でテスト・リリースビルド・clippy）

### 実測（Apple M3 Ultra / macOS 26.4）

| 指標 | v1.5.3 | v26.1.0 |
|---|---|---|
| DMG | 約 175 MB | 約 7 MB |
| 常駐 RSS | 約 300 MB | 約 115 MB |
| 起動〜UI ready | 数秒 | 約 1.0 秒 |

### 既知の制限

- WYSIWYG 編集は非対応（ソース + プレビュー）。原文破壊を避けるための設計判断
- Windows / Linux は CI 検証のみで配布物は未作成
- サイト（Studio RIZI）の v26.1 掲載は未実施

v26.0.1 — Rust rewrite (pre-release)

First release of the Rust/Tauri 2 line. The v1.5.x Python application remains the previous stable line.

### Highlights

- Full rewrite of the document engine in Rust (`mdv-core`): parsing, sanitization, settings, themes and file I/O no longer depend on Python or Qt.
- Native macOS window, menu bar, file associations, Finder "Open With", single instance and window-state restoration.
- Offline KaTeX math and Mermaid diagrams, bundled with the app.
- In-page search (Cmd+F) with highlight and next/previous navigation.
- Source-of-truth editing: the Markdown source is never reconstructed from HTML, so saving can no longer rewrite or damage the document.
- Ad-hoc signed, not notarized (same policy as v1.5.x).
- Security hardening: HTML is sanitized in Rust (ammonia) and file writes are restricted to paths the user explicitly chose in a save/open dialog.

### Measured (Apple Silicon, macOS 26.4)

| Metric | v1.5.3 (Python/Qt) | v26.0.1 (Rust/Tauri) |
|---|---|---|
| App binary | — (PyInstaller bundle) | 7.7 MB |
| DMG | ~175 MB | see asset |
| Cold start | ~8.5 s (Windows), several seconds on macOS | ~1 s |
| Peak RSS (main process) | ~300 MB total | ~44 MB (main) + WebView |

### Known limitations

- PDF export uses the macOS print dialog ("Save as PDF").
- WYSIWYG Markdown editing is replaced by source + preview.
- Windows/Linux builds are not shipped in this release.
- Google Drive / OneDrive upload is not implemented.

### Upgrade notes

Settings are read from the existing `~/.mdviewer/settings.json` (unknown keys are ignored, missing keys use defaults). Clipboard phrases are read from `~/.mdviewer/clipboard.json`. The Python app can still be used side by side.