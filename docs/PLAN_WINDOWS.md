# MD Viewer Pro v2.0.0 — Windows 版 実装計画

> 対象: `oriyu90/MD-Viewer-Pro` の `v2.0.0`（Rust + Tauri 2 リライト）。
> 作業ブランチ: `windows-v2.0.0`（`v2.0.0` = `ff64ddf` 起点）。
> 目的: macOS 版 v2.0.0 と同等の機能を Windows 10/11 x64 で提供し、OS ネイティブ統合・
> 独自インストーラー・コントロールパネルからのアンインストールを実現する。

---

## 1. 調査結果（現状）

### 1.1 v2.0.0 の正体

- `MD-Viewer-Pro` の `v2.0.0` は **Python/PySide6 版ではなく Rust + Tauri 2 版**。
  - `Cargo.toml` / `apps/desktop` / `crates/mdv-core` / `ui/` 構成。
  - 旧 Python 版は `reference/main_v1.5.3.py` に退避されている。
  - `v2.0.0` タグは `v26-rust` 系譜。`origin/main` は旧ベータ文書のまま。
- Windows 公式手順は `docs/BUILD_CROSS_PLATFORM.md` に「`cargo build` のみ。
  インストーラーは Tauri CLI で NSIS」とあるが、`bundle.active=false` で
  `icon.ico` も無く、そのままではビルドできない。
- ベースライン検証: `apps/desktop/icons/icon.ico` を生成した状態で
  `cargo check -p md-viewer-pro` が成功（Windows / Rust 1.98 / WebView2）。

### 1.2 Windows 非対応・macOS 固定の箇所

| 分類 | 現状 | 必要な対応 |
| --- | --- | --- |
| アイコン | `icons/icon.icns` のみ | `icon.png` から `icon.ico` を生成し `bundle.icon` に追加 |
| 設定保存先 | `~/.mdviewer` 固定 | `%APPDATA%\MDViewerPro`。旧 `~/.mdviewer` からの移行 |
| 既定フォント | `Helvetica Neue` / ヒラギノ | `Yu Gothic UI` と Windows フォールバック |
| システムテーマ | 非 macOS は常にダーク | `AppsUseLightTheme` を読む |
| 単一インスタンス | macOS の Unix socket のみ | Windows は名前付きミューテックス/パイプ。`--` 引数転送 |
| ファイルを開く | `RunEvent::Opened` は macOS のみ | 起動引数 + 2 個目以降 + 既存インスタンス転送 |
| メニュー | macOS 用（サービス/Dock/Finder） | Windows 用メニュー（ファイル/編集/表示/ツール/ヘルプ） |
| エクスプローラー表示 | `open::that(path)` でファイルを開く | `explorer /select,` |
| リンクを開く | `open::that` | Windows の既定ブラウザで開く（現状動作、検証対象） |
| PDF 書き出し | macOS `WKPDFConfiguration` のみ。他 OS はエラー | WebView2 `PrintToPdf` 実装 + UI/CSS 分岐 |
| スクリーンショット | macOS `takeSnapshot` のみ | 必須ではない（検証用）。今回は対象外と明記 |
| ファイル関連付け | なし | HKCU へ ProgID / OpenWith / Default Apps 登録 |
| インストーラー | なし（Tauri CLI 前提） | 独自 NSIS。per-user・管理権限不要・ARPN 登録 |
| アンインストール | なし | コントロールパネル/設定アプリから可能。設定は保持 |

### 1.3 参考にした既存実装

- 旧 Python Windows 版（`MD-Viewer-Pro-src/windows/installer.nsi`,
  `register_assoc.ps1`, `main.py` の Windows 分岐）:
  - `%APPDATA%\MDViewerPro`、Yu Gothic UI、LF 保存、単一インスタンス、
    per-user NSIS、HKCU のみ、任意の関連付け。
- `WAKARU-windows`（Tauri 2 の Windows 配布）:
  - ペイロード + セットアップ + SHA256 の packaging パターン。
- 共通ルール:
  - `common rules.md` ルール 1/2/3/4/5/6/8、`STUDIO-RIZI-PROJECT-HOSTING.md`、
    `MD-Viewer-Pro.md`（署名は実態どおり。Windows は署名なし）。

---

## 2. 設計方針

### 2.1 互換性

- 変更は `#[cfg(windows)]` / `cfg!(windows)` で囲み、macOS/Linux の挙動を変えない。
- ただし UI フォールバックへの Windows フォント追加は全 OS で無害なので共通化する。
- v2.0.0 の機能（MD編集 / TXT編集 / A4 / 太字 / 設定永続化 / テーマ / クリップ）は維持。

### 2.2 設定・データ

- 設定ディレクトリ: `%APPDATA%\MDViewerPro`
  - `settings.json` / `clipboard.json` / `themes/` / `fonts/`
  - 旧 `~/.mdviewer` が存在し新ディレクトリが無い場合、1 回だけコピー移行。
  - 破損時は従来どおり `.bak-<unix>` へ退避し既定値で起動。
- 既定フォント: `Yu Gothic UI`。候補は
  `Yu Gothic UI` / `Yu Gothic` / `Meiryo UI` / `Segoe UI` / `MS Gothic` /
  `Noto Sans JP` / `Times New Roman`。
- エディタは等幅（`Consolas` をフォールバックに追加）。

### 2.3 単一インスタンスとファイル起動

- Windows: `tauri-plugin-single-instance` を最初のプラグインとして登録。
  - 2 個目の起動は既存プロセスへ argv を転送して終了。
  - 転送されたパスを `AppState::offer_path` に積み、UI 準備前なら
    `ui_ready` で流す（既存 macOS と同じ取りこぼし対策）。
  - ウィンドウを `show` / `unminimize` / `set_focus`。
- macOS: 既存の Unix socket 実装を維持。
- 起動引数のパースは既存 `startup_paths()` を共用（フラグ除外・存在ファイルのみ）。

### 2.4 OS ネイティブ統合

- メニュー: Windows は `ファイル / 編集 / 表示 / ツール / ヘルプ`。
  - `エクスプローラーで表示`、`既定のアプリ設定を開く`、`バージョン情報`。
  - アクセラレータは `CmdOrCtrl`（Windows では Ctrl）。
- `reveal_path`: `explorer.exe /select,"<path>"`。
- `open_external`: `http/https/mailto` のみ許可し、Windows の既定ブラウザで開く。
- `open_default_apps_settings`: `ms-settings:defaultapps?registeredAppUser=MDViewerPro`
  （失敗時は `ms-settings:defaultapps`）。
- タスクバー識別: `SetCurrentProcessExplicitAppUserModelID("Yuki_Orita.MDViewerPro")`。
- 関連付け（HKCU、管理者不要）:
  - ProgID: `MDViewerPro.md` / `MDViewerPro.txt` / `MDViewerPro.yml`
  - `OpenWithProgids` に `.md .markdown .mdown .mkd .txt .yml .yaml`
  - `Applications\MDViewerPro.exe`（Open with 一覧）
  - `App Paths\MDViewerPro.exe`
  - `Software\MDViewerPro\Capabilities` + `RegisteredApplications`
    （Windows の「既定のアプリ」画面に表示）
  - 既定アプリの強制変更はしない（Windows の UserChoice 保護のため）。
    インストーラーの任意項目 / `ms-settings` からユーザーが選ぶ。

### 2.5 PDF 書き出し（Windows）

- WebView2 の `ICoreWebView2_7::PrintToPdf` を使用。
- JS 側は `platform !== "macos"` のとき、既存のページ分割スペーサーを付けず、
  A4 幅・余白を維持したまま WebView2 に印刷させる。
- `@media print` の `body.pdf-export` 専用上書きで、幅・余白・配色・
  `print-color-adjust: exact` を保持する。
- 失敗時はエラートースト（既存 UI）に返す。印刷ダイアログ（`window.print()`）は
  従来どおり利用可能。

### 2.6 インストーラー（独自 NSIS、署名なし）

- NSIS 3 / Unicode / MUI2 / 日本語・English。
- `RequestExecutionLevel user`、`$LOCALAPPDATA\Programs\MDViewerPro`。
- コンポーネント:
  - 本体（必須）
  - スタートメニュー（既定 ON）、デスクトップ（任意）
  - ファイル関連付け + Default Apps 登録（任意・既定 ON。既定アプリは強制しない）
- コントロールパネル/設定アプリ用:
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\MDViewerPro`
  - `DisplayName` / `DisplayVersion` / `Publisher` / `DisplayIcon` /
    `InstallLocation` / `UninstallString` / `QuietUninstallString` /
    `EstimatedSize` / `NoModify` / `NoRepair`
- アンインストーラー:
  - 実行中プロセスを終了（`taskkill /IM MDViewerPro.exe`）
  - 自分が登録したキー・ショートカット・`$INSTDIR` のみ削除
  - `%APPDATA%\MDViewerPro`（設定・クリップ・テーマ・フォント）は保持
  - サイレント `/S` 対応
- 署名なし。SmartScreen 警告を README / サイト / 同梱 TXT に明記。
  「署名済み」とは書かない（共通ルール 8 準用）。

### 2.7 配布物

- `MDViewerPro-2.0.0-win64-Setup.exe`
- `MDViewerPro-2.0.0-win64-portable.zip`
- それぞれ SHA256 を算出し、Release 本文と保守文書へ記録。
- 既存 Release `v2.0.0` に追加（タグは動かさない）。

---

## 3. 実装ファイル一覧

### 3.1 アプリ本体

- `apps/desktop/icons/icon.ico`（新規、`icon.png` から生成）
- `apps/desktop/tauri.conf.json`（icon / Windows 設定）
- `apps/desktop/Cargo.toml`（Windows 依存: single-instance, webview2-com, windows）
- `apps/desktop/src/main.rs`（プラグイン登録、AppUserModelID、Windows 起動）
- `apps/desktop/src/state.rs`（Windows 単一インスタンス、前面化）
- `apps/desktop/src/menu.rs`（Windows メニュー分岐）
- `apps/desktop/src/commands.rs`（テーマ、reveal、既定アプリ、PDF、フォント）
- `crates/mdv-core/src/settings.rs`（`%APPDATA%`、移行、既定フォント）
- `ui/js/app.js`（Windows PDF 分岐、フォントフォールバック）
- `ui/css/app.css`（Windows フォント、PDF 印刷上書き）

### 3.2 配布・インストーラー

- `windows/installer.nsi`（新規）
- `windows/register_assoc.ps1` / `windows/unregister_assoc.ps1`（新規）
- `windows/FIRST_LAUNCH_WINDOWS.txt`（新規、日英）
- `windows/README.md`（保守用）
- `scripts/package_windows.ps1`（新規）
- `docs/BUILD_CROSS_PLATFORM.md`（Windows 手順更新）

### 3.3 ドキュメント・公開

- `README.md`（Windows インストール・動作環境・アンインストール）
- `RELEASE_NOTES.md`（v2.0.0 Windows 追記）
- `docs/RELEASE_BODY_v2.0.0_windows.md`（新規、日英）
- `studio-rizi` の `website/projects/md-viewer-pro/index.html`（v2.0.0 / Windows リンク / 4 言語）
- 必要に応じ `studio-rizi/website/sitemap.xml` の lastmod
- `common-rules-document/MD-Viewer-Pro.md`（v2.0.0 Windows 実装・配布記録）

---

## 4. 作業区分

1. **プラットフォーム層**（Rust / UI フォント）
   - `settings.rs`, `state.rs`, `main.rs`, `menu.rs`, `commands.rs`（PDF 以外）,
     `Cargo.toml`, `tauri.conf.json`, `ui/css/app.css`, `ui/js/app.js`（フォントのみ）。
2. **配布・インストーラー**（Rust 以外）
   - `windows/*`, `scripts/package_windows.ps1`, `docs/BUILD_CROSS_PLATFORM.md`。
3. **PDF 書き出し**
   - `commands.rs` の `export_pdf`、`ui/js/app.js`、`ui/css/app.css`。
4. **README / RELEASE 文書**
   - `README.md`, `RELEASE_NOTES.md`, `docs/RELEASE_BODY_v2.0.0_windows.md`。
5. **紹介サイト**
   - `studio-rizi` の MD Viewer Pro ページ 4 言語 + 検証。

---

## 5. 検証計画

### 5.1 自動

- `cargo test --workspace`
- `cargo clippy -p mdv-core -- -D warnings`（既存 CI と同じ）
- `cargo build --release -p md-viewer-pro`
- `scripts/package_windows.ps1` で Setup.exe / portable ZIP / SHA256 生成
- `makensis` のコンパイル成功
- `studio-rizi` で `npm run build` / `validate` / `count-files` / `npm test`

### 5.2 実機（この Windows PC）

- サイレントインストール `/S` → ファイル・レジストリ・ARPN 登録を確認
- インストール版 `MDViewerPro.exe` 起動 → ウィンドウ表示・設定保存先確認
- `.md` を関連付けて起動 → 既存インスタンスへ転送（プロセス 1 個）
- 設定 `%APPDATA%\MDViewerPro\settings.json` の生成・再起動復元
- システムテーマ（ライト/ダーク）取得
- PDF 書き出し（可能ならページ数・サイズ確認）
- サイレントアンインストール `/S` → ファイル・キー・ショートカット除去、
  設定ディレクトリ保持を確認
- SmartScreen: 署名なしのため警告は仕様。文書に明記。

### 5.3 公開後

- Release `v2.0.0` に 2 資産が追加され、HTTP 206 で取得できること
- `https://studio-rizi.pages.dev/projects/md-viewer-pro/` と
  `/en/`, `/zh/`, `/pt/` が HTTP 200、Windows ボタンが新資産を指すこと
- SHA256 が Release 本文・保守文書・実ファイルで一致すること

---

## 6. リスクと対策

| リスク | 対策 |
| --- | --- |
| macOS への回帰 | すべて `cfg(windows)` で分岐。macOS の既存テストとコードパスを変更しない |
| PDF の WebView2 COM 実装 | `webview2-com` の型を Tauri と同一バージョンに固定。失敗時は既存の印刷ダイアログへフォールバック |
| 関連付けの乗っ取り | 既定アプリは強制しない。OpenWith / Default Apps 候補のみ。アンインストールは自分のキーだけ削除 |
| 署名なし | Authenticode 未取得を明記。SmartScreen 手順を 4 言語で案内 |
| 設定移行の破壊 | 新ディレクトリが無い時だけコピー。失敗しても既定値で起動。`.bak` 退避 |
| 単一インスタンスの競合 | 公式プラグインを最初に登録。引数は上限付きキュー |
| リリース資産の不整合 | 実ファイルの SHA256 を一次情報にし、本文・保守文書・サイトを同時更新 |

---

## 7. 完了条件

- [ ] Windows 10/11 x64 でビルド・起動できる
- [ ] `%APPDATA%\MDViewerPro` に設定が保存され、再起動で復元される
- [ ] `.md` をダブルクリック / Open with から開ける（単一インスタンス）
- [ ] メニューからエクスプローラー表示・既定アプリ設定・印刷ができる
- [ ] システムテーマに追従する
- [ ] PDF 書き出しが動作する（WebView2）
- [ ] Setup.exe で簡単にインストールでき、設定アプリ/コントロールパネルから
      アンインストールできる
- [ ] ポータブル ZIP が動作する
- [ ] 署名なしの注意が README / サイト / 同梱 TXT / Release に一致して書かれている
- [ ] Release `v2.0.0` に Windows 2 資産が追加されている
- [ ] 紹介サイト 4 言語が v2.0.0 と Windows リンクに更新されている
- [ ] `common-rules-document/MD-Viewer-Pro.md` が実態に更新され push されている
