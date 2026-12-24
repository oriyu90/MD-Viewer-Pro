# クロスプラットフォーム・ビルド手順

## 共通

```bash
cargo test --workspace
cargo build --release -p md-viewer-pro
```

UI は `ui/` の静的ファイルを `tauri.conf.json` の `frontendDist` が埋め込むため、
Node/npm は不要です。

## macOS

```bash
# ネイティブビルド（この Mac のアーキテクチャ）: Intel Mac なら x86_64
./scripts/package_macos.sh

# Intel / Apple Silicon 両対応の DMG を作る場合（推奨）
rustup target add x86_64-apple-darwin aarch64-apple-darwin
./scripts/package_macos.sh --universal

# アーキテクチャを明示指定する場合
./scripts/package_macos.sh --target x86_64-apple-darwin
```

- `.app` を組み立て、ad-hoc 署名し、DMG を作成します。
- DMG 名にはアーキテクチャが付きます（例: `MDViewerPro-2.0.0-macOS-Intel.dmg`、
  `...-Universal.dmg`）。v2.0.0 では Apple Silicon 用（arm64）と Intel 用（x86_64）の
  2 本を配布しています。Universal を作る場合は `--universal` を使います。
- `--skip-build` を付けるとビルドをスキップして既存のバイナリをパッケージします。
- Apple Developer Program 加入後は `codesign` を Developer ID に、`xcrun notarytool` を追加してください。

## Windows

```powershell
cargo build --release -p md-viewer-pro
```

- WebView2 Runtime が必要です（Windows 11 は標準搭載、Windows 10 は Evergreen を配布）。
- 配布用インストーラーは Tauri CLI（`cargo install tauri-cli`）で
  `cargo tauri build --bundles nsis` を実行してください（`tauri.conf.json` の `bundle.active` を `true` に変更）。
- 署名は Authenticode 証明書（SmartScreen 警告の解除）が必要です。

## Linux

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev librsvg2-dev patchelf imagemagick
./scripts/package_linux.sh        # dist/MDViewerPro-<version>-linux-amd64.deb を生成
```

- WebKitGTK 4.1 が必要です（Ubuntu 22.04 / Debian 12 以降、配布検証は Debian 13）。
- 配布は `.deb`（`scripts/package_linux.sh` が `/usr/bin` 配置・desktop ファイル・
  hicolor アイコン・MIME 関連付け・依存ライブラリ申告を含むパッケージを作る）。
  AppImage は WebKitGTK を同梱できず 70MB+ になります。
- PDF 書き出しは WebKitGTK の印刷操作で PDF ファイルへ直接書き出します。
  印刷（Ctrl+P）は GTK の印刷ダイアログ（「ファイルへ出力」で PDF 保存可）です。
- 単一インスタンス転送は Unix ソケットで macOS と共通実装（`cfg(unix)`）。
- CI: `.github/workflows/release-linux.yml` がタグ push 時に .deb をビルドして Release へ追加します。

## CI

`.github/workflows/build.yml` が macOS / Windows / Ubuntu で
コアテスト・リリースビルド・clippy を実行します。
macOS ジョブは両 Rust ターゲット（x86_64 / aarch64）を追加し、
`package_macos.sh --universal` で arm64 + x86_64 の DMG をビルドして
artifact（`MDViewerPro-macOS-universal`）としてアップロードします。
