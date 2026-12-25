# Release notes

## v2.0.0 — Linux 版の入力・選択ボックスを修正（2026-12-26）

Linux 版（Debian 13 / x86_64）で報告された入力と表示の不具合を修正し、
同じ `v2.0.0` Release の Linux 資産を差し替えました。タグ・Latest・
macOS / Windows の資産は変更していません（修正はすべて Linux 限定です）。

- 変換中の文字が入力欄に表示されない問題を修正。WebKitGTK では wry が
  IME の preedit（変換中の下線付き表示）を無効化しており、確定するまで
  文字が見えませんでした。Linux ではウィンドウ生成後に preedit を
  有効化し、変換中の文字をキャレット位置に下線付きで表示します。
- 選択ボックスが白枠に白文字で読めない問題を修正。ネイティブ描画の
  色をアプリのテーマへ追従させる `color-scheme` と、Linux 限定の
  自前描画（矢印付き）に切り替え、ダーク / ライト両方で読めるようにしました。
- Linux の軽微な動作不具合を修正。Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y の
  取り消し・やり直しが編集中の入力に効くようにし、IME 変換中に
  Enter（確定）や Tab、ショートカットを横取りしないようガードを追加しました。
- 差し替え資産: `MDViewerPro-2.0.0-linux-amd64.deb`（4,435,640 bytes）
  SHA-256 `b082cd60b8781373cac595caba1284d9f1fd3efc77f4705e7424e40555328a7b`
  （`.sha256` も同時差し替え）
- 検証（Debian 13 / KDE Wayland + fcitx5 + mozc 実機）: 変換中の文字が
  入力欄に下線付きで表示されること、選択ボックスがダーク / ライト両方で
  読めること、Ctrl+Z で取り消せることを画面で確認。
  `cargo test --workspace` 43 件、`cargo clippy -- -D warnings` 警告 0、
  `--selftest` は `ok=true`。

## v2.0.0 — macOS Intel 版を追加（2026-12-16）

`v2.0.0` の macOS 配布物は arm64（Apple Silicon）のみで、Intel Mac では
`Bad CPU type in executable` になっていました。同じ v2.0.0 のソースから
**x86_64 ネイティブビルド**を作成し、同じ Release に追加しました。
タグ・Latest・既存の資産は変更していません。

- 追加資産: `MDViewerPro-2.0.0-macOS-Intel.dmg`（7,505,661 bytes）
  SHA-256 `e6e3f0c8778772788f3eb349e72d681b569693be71d7d59e8d110b7f112bc9a5`
  / `Mach-O 64-bit executable x86_64`（Rosetta 不要）
- 生成: `./scripts/package_macos.sh --skip-build --target x86_64-apple-darwin`
  （`--universal` で arm64 + x86_64 の 1 本にまとめることもできます）
- 検証（Intel Core i5-7360U / macOS 13.7.8 / Rust 1.100 / SDK 13.3）:
  起動、閲覧、MD編集、TXT編集、PDF書き出し、設定の復元、Finder からの起動、
  単一インスタンスを確認。`cargo test --workspace` 34 件、
  `cargo clippy -p mdv-core -- -D warnings` 警告 0、`--selftest` は `ok=true`。
- 署名は **ad-hoc・未公証** です（v2.0.0 と同じ）。
- 補足: `--selftest` の A4 フィット判定（`a4FitsW` / `a4FitsH`）は、macOS 13 の
  WebKit が `getBoundingClientRect()` に CSS `zoom` を反映しないため false に
  なります。スクリーンショットで A4 ページ全体が収まる（61%）ことを確認済みで、
  表示の不具合ではありません。測定式の修正は次版で行います。

## プレリリース表記

| 表示 | バージョン | 内容 |
|---|---|---|
| α0.1 | alpha.0.1 | 初回プレビュー |
| β1.0 | beta.1.0 | 機能完成 |
| β1.1 | beta.1.1 | v1.5.3 デザイン整合 |
| β2.0 | beta.2.0 | MD編集 / TXT編集 の分離 |
| β2.1 | beta.2.1 | v1.5.3 のツールバー / ダイアログ形状 |
| β3.0 | beta.3.0 | 白文字・太字・表ボタン・目次 |
| β4.0 | beta.4.0 | 標準アプリ対応 / TXT 保存維持 / ツールバー縦幅 |


## v26.4.0 — 標準アプリ対応・TXT 保存の維持・ツールバー縦幅（β4.0）

- **標準アプリ**: Info.plist の書類型を Markdown（Owner/Editor）/ Plain Text（Alternate/Editor）/
  YAML（Alternate/Viewer）に分割し、`net.daringfireball.markdown` の UTI を宣言。
  Finder・`open`・ダブルクリックで確実に開くよう、起動直後に届くパスを
  UI 準備完了まで保持してから流す（β3.0 までは取りこぼしていた）。
  Dock 再クリックで前面化、既存インスタンスへの転送も前面化する。
- **TXT 保存**: `.txt` を開いて書式ツールバーを使わなければ、保存も `.txt` のまま。
  Markdown 記法を追加した場合だけ `.md` への変換を確認する。
- **ツールバー縦幅**: 従来の 0.9 倍を基準に、ウィンドウ縦幅に応じて 1.0〜0.8 倍。
  幅の段階変化は 180ms で滑らかに補間する。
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

First release of the Rust/Tauri 2 line. The v1.5.x Python application remains the
previous stable line.

### Highlights

- Full rewrite of the document engine in Rust (`mdv-core`): parsing, sanitization,
  settings, themes and file I/O no longer depend on Python or Qt.
- Native macOS window, menu bar, file associations, Finder "Open With", single
  instance and window-state restoration.
- Offline KaTeX math and Mermaid diagrams, bundled with the app.
- In-page search (Cmd+F) with highlight and next/previous navigation.
- Source-of-truth editing: the Markdown source is never reconstructed from HTML, so
  saving can no longer rewrite or damage the document.
- Ad-hoc signed, not notarized (same policy as v1.5.x).
- Security hardening: HTML is sanitized in Rust (ammonia) and file writes are restricted to
  paths the user explicitly chose in a save/open dialog.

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

Settings are read from the existing `~/.mdviewer/settings.json` (unknown keys are
ignored, missing keys use defaults). Clipboard phrases are read from
`~/.mdviewer/clipboard.json`. The Python app can still be used side by side.
