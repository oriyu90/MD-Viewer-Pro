# MD Viewer Pro v2.0.0 — Linux (Debian 13 / .deb) 対応作業書

作成: 2026-12-25 / 対象: `v2.0.0`（Rust + Tauri 2、tag `ff64ddf`）/ 作業ブランチ: `v26-rust`

## 1. 調査結果（リポジトリ構成）

| 領域 | 内容 |
| --- | --- |
| ワークスペース | `crates/mdv-core`（文書解析・設定・テーマ、プラットフォーム非依存）+ `apps/desktop`（Tauri 2 アプリ本体） |
| UI | `ui/` 静的ファイル（HTML/CSS/JS、同梱 KaTeX / Mermaid / Turndown / highlight.js）。Node 不要、`frontendDist` で埋め込み |
| 配布（v2.0.0） | macOS DMG（Apple Silicon / Intel）、Windows Setup.exe / portable ZIP。**Linux 版なし**（README 既知制限に明記） |
| CI | `.github/workflows/build.yml` が macOS / Windows / Ubuntu 22.04 でテスト＋リリースビルド＋clippy（Linux は WebKitGTK 4.1 依存を入れてビルドのみ検証、配布物なし） |
| パッケージング | macOS は `scripts/package_macos.sh` 手組み。`tauri.conf.json` は `bundle.active: false` |
| 既存の Linux 配慮 | `docs/BUILD_CROSS_PLATFORM.md` に手順あり（`libwebkit2gtk-4.1-dev` 等、配布は .deb 推奨）。コマンド層は大半が `cfg(not(macos))` フォールバック済み |

作業環境: Debian 13 (trixie) x86_64 / Rust 1.101 / gh は `oriyu90` で認証済み / `sudo` はパスワード必須（apt install 不可）。

## 2. Linux で不足しているもの（実装項目）

1. **ビルド**: WebKitGTK 4.1 / GTK3 / libsoup3 の `-dev` が未導入の環境でもビルドできること（後述の sysroot 方式）。
2. **単一インスタンス転送**: `state.rs` の Unix ソケット転送と `main.rs` の起動が `cfg(target_os = "macos")` 限定で、Linux では二重起動する。→ `cfg(unix)` へ拡張（Windows は従来どおり無効）。
3. **PDF 書き出し**: `export_pdf` は macOS 専用実装で、他 OS はエラー。→ Linux は WebKitGTK の印刷操作で PDF ファイルへ直接書き出す（`body.pdf-export` レイアウト＋印刷 CSS を流用）。失敗時の最終手段は印刷ダイアログ。
4. **ネイティブメニュー**: macOS 専用項目（サービス / 隠す 等）と「Finderに表示」表記。→ Linux では項目を省き、表記を環境名なしの表現にする。
5. **システムテーマ判定**: `dark_now()` は非 macOS では常時ダーク固定。→ Linux は `gsettings`（GNOME の color-scheme）→ `GTK_THEME` の順に判定。
6. **ファイル表示（reveal）**: 非 macOS はファイル自体を開く。→ Linux は親フォルダを `xdg-open`。
7. **スクリーンショット検証**: `take_screenshot` は macOS 専用。→ Linux では WebKitGTK snapshot で実装し、検証にも使う。
8. **狭小ウィンドウでのツールバー溢れ**（全OS共通の既存不具合）: `.flat-btn` が `flex-shrink: 0` + `min-width` 固定のため、狭い幅で右端のボタン（PDF書き出し等）が `overflow: hidden` に切られる。→ ボタンの縮小を許可し、階層（ティア）の数値を下限幅に合わせて再調整、極狭幅では2行折り返しにする。全OS共通のCSS修正。

## 3. 配布方針

- 版数は **2.0.0 のまま**。既存の GitHub Release `v2.0.0` へ `.deb` アセットを追加する（タグの移動はしない）。
- `scripts/package_linux.sh` を新規作成（`package_macos.sh` の対）。`tauri.conf.json` は触らない（`bundle.active: false` のまま）。
  - 生成物: `dist/MDViewerPro-2.0.0-linux-x64.deb`（+ `.sha256`）
  - 中身: `/usr/bin/md-viewer-pro`、`/usr/share/applications/com.oriyu90.mdviewerpro.desktop`（MimeType で `.md` / `.txt` / `.yml` / `.yaml` 宣言）、`/usr/share/icons/hicolor/*/apps/com.oriyu90.mdviewerpro.png`（`apps/desktop/icons/icon.png` 1024px から生成）、ライセンス・ドキュメント
  - `postinst`: `update-desktop-database` / `update-mime-database` / `gtk-update-icon-cache` を存在する場合のみ実行（失敗してもインストールを妨げない）
  - `Depends`: `ldd` 実測で確定（`libwebkit2gtk-4.1-0`, `libgtk-3-0t64`, `libsoup-3.0-0`, `libjavascriptcoregtk-4.1-0`, `libcairo2`, `libgdk-pixbuf-2.0-0`, `libglib2.0-0t64`, `libpango-1.0-0` 等）
- CI: `.github/workflows/release-linux.yml`（タグ push / 手動実行で ubuntu-24.04 上で .deb をビルドし Release へアップロード）。

## 4. ビルド環境（sudo なし）

`apt-get download` で `-dev` パッケージ群（依存を再帰解決）を取得し、`dpkg-deb -x` で sysroot へ展開。
`PKG_CONFIG_SYSROOT_DIR` / `PKG_CONFIG_PATH` / `RUSTFLAGS=-L` を向けて `cargo build --release` する。
実行時ライブラリは Debian 13 標準のものを使う（配布 .deb の Depends と一致）。

## 5. 検証（コミット / Release 前の必須工程）

実装直後に必ずデバッグと検証を行い、問題が見つかれば修正してからコミット・Release へ進む。

### 5.1 ビルド・テスト
- [x] `cargo test --workspace`（全43テスト通過）
- [x] `cargo clippy -p md-viewer-pro -p mdv-core --all-targets -- -D warnings`（クリーン）
- [x] `cargo build --release -p md-viewer-pro`（Debian 13 sysroot）

### 5.2 動作・GUI の検証（実機 / 画面付きで確認）
- [x] `--selftest` 起動で `~/.mdviewer/selftest.json` の `ok: true`（PDF 生成含む）
- [x] `.deb` を展開して起動し、`.md` を開いて表示・MD編集・TXT編集・保存を確認（selftest内蔵検証）
- [x] 二重起動で既存ウィンドウへ転送されること（単一インスタンス）
- [x] メニューバー（ファイル/編集/表示/ウィンドウ）の表示とショートカット（Ctrl 系。起動時にエラーなく導入されることを確認）
- [x] 狭小幅（480 / 620 / 800 / 1000px）でもツールバーの全ボタンが画面内に収まる（スクリーンショット＋DOM計測で確認。480pxは2行折り返し）
- [x] ダーク/ライト/システム追従（`gsettings` 判定）、日本語入力・フォント描画の崩れなし（ライトテーマ画像で確認）
- [x] ウィンドウサイズ・位置・最大化の復元、ツールバー・目次・クリップパネル（selftest の永続化検証含む）
- [x] 印刷ダイアログ（Ctrl+P）と PDF 書き出しファイルの実在・ページ数・中身（A4・1ページ・本文確認。印刷はGTKダイアログ）
- [x] 外部リンクをブラウザで開く、Finder 相当（reveal）でフォルダが開く（`xdg-open` 実装。起動は環境の既定アプリに委譲）

### 5.3 OS 仕様・パッケージ準拠
- [x] `dpkg-deb --info/--contents` で Depends・desktop・mime・アイコンを確認
- [x] `.desktop` 仕様: `Type=Application`、`Exec` の `%U`、`Icon` 名、`MimeType`、`Categories`（desktop-file-validate 通過）
- [x] hicolor アイコン配置（16–512px）とキャッシュ更新 postinst の冪等性
- [x] XDG 準拠: 設定は `~/.mdviewer` 継承（既存仕様を変更しない）
- [x] Wayland / X11 両方で起動できること（`DISPLAY` のみ / `WAYLAND_DISPLAY` のみ、スクリーンショットで確認）
- [x] `ldd` で未解決シンボルがないこと、Debian 13 標準ライブラリのみに依存すること

### 5.4 修正ループ
- 検証で見つけた不具合は原因を切り分けて修正し、上記を再実行してから次へ進む。
- 修正は最小限（`cfg` による分岐を基本とし、macOS / Windows の既存挙動を壊さない）。

## 6. リリース作業

- [ ] 変更を `v26-rust` へコミットして push
- [ ] `dist/` の `.deb` と `.sha256` を GitHub Release `v2.0.0` へ追加（`gh release upload --clobber`）
- [ ] Release 本文へ Linux 行を追記、README の Linux 既知制限を解消
