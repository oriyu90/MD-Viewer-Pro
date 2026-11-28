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
  `...-Universal.dmg`）。v2.0.0 の公式 DMG は arm64 のみだったため、Intel Mac では
  Universal または `--target x86_64-apple-darwin` のビルドを使用してください。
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
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
cargo build --release -p md-viewer-pro
```

- WebKitGTK 4.1 が必要です（Ubuntu 22.04 / Debian 12 以降）。
- 配布は `.deb` / Flatpak を推奨。AppImage は WebKitGTK を同梱できず 70MB+ になります。
- PDF 書き出しは macOS 専用実装です（他 OS では印刷ダイアログを使用）。

## CI

`.github/workflows/build.yml` が macOS / Windows / Ubuntu で
コアテスト・リリースビルド・clippy を実行します。
macOS ジョブは両 Rust ターゲット（x86_64 / aarch64）を追加し、
`package_macos.sh --universal` で arm64 + x86_64 の DMG をビルドして
artifact（`MDViewerPro-macOS-universal`）としてアップロードします。
