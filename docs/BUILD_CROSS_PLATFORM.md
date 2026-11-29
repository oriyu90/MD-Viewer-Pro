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
./scripts/package_macos.sh
```

- `.app` を組み立て、ad-hoc 署名し、DMG を作成します。
- Apple Developer Program 加入後は `codesign` を Developer ID に、`xcrun notarytool` を追加してください。

## Windows

### 前提条件

- **Rust (MSVC toolchain)**: `rustup default stable-x86_64-pc-windows-msvc`
- **WebView2 Runtime**: Windows 11 は標準搭載。Windows 10 は Evergreen ブートストラップ版を別途インストール
- **NSIS 3**: `C:\Program Files (x86)\NSIS\makensis.exe` または PATH に配置
- **PowerShell 5.1+** (Windows 10/11 標準搭載)

### ビルド・パッケージング

```powershell
# フルビルド（cargo + NSIS インストーラー + ポータブル ZIP + SHA256）
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1

# cargo ビルドをスキップ（既存の target/release を使用）
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -SkipBuild

# NSIS コンパイルをスキップ（ペイロード + ポータブル ZIP のみ）
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -SkipInstaller

# バージョンを上書き（tauri.conf.json の version を読まずに指定）
powershell -ExecutionPolicy Bypass -File scripts\package_windows.ps1 -Version "2.0.1"
```

### 出力物

```
dist-win/
├── MDViewerPro-<version>-win64-Setup.exe           # NSIS インストーラー（ユーザー単位、管理者不要）
├── MDViewerPro-<version>-win64-Setup.exe.sha256
├── MDViewerPro-<version>-win64-portable.zip        # ポータブル版（トップレベルに MDViewerPro/ フォルダ）
└── MDViewerPro-<version>-win64-portable.zip.sha256
```

- SHA256 ファイルは小文字 16 進・改行なし
- インストーラーは `%LOCALAPPDATA%\Programs\MDViewerPro` に展開（ユーザー単位、UAC 不要）
- アンインストール: 設定 > アプリ > インストールされているアプリ、またはコントロールパネル > プログラムと機能、または `uninstall.exe /S`（サイレント）
- **設定ファイル (%APPDATA%\MDViewerPro) はアンインストール後も保持されます**

### インストーラーの特徴（独自 NSIS、署名なし）

- NSIS 3 / Unicode / MUI2 / 日本語・English 言語選択
- コンポーネント: 本体(必須) / スタートメニュー / デスクトップ / ファイル関連付け+Default Apps登録(既定ON)
- 既定アプリの**強制変更はしない**（Windows の UserChoice 保護により不可）。「開くプログラム」および「既定のアプリ」画面に候補として登録のみ
- ARPN (Add/Remove Programs) 登録: `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\MDViewerPro`
- レジストリはすべて HKCU（管理者権限不要）
- **コード署名なし** → SmartScreen で「Windows によって PC が保護されました」と表示される
  - 対処: 「詳細情報」→「実行」で起動可能。これは仕様です
  - 署名済みとは記載しない（共通ルール 8 準用）

### ポータブル版の使い方

1. ZIP を展開 → フォルダ内の `MDViewerPro.exe` を実行
2. 右クリック → プロパティ →「ブロックの解除」にチェック → 適用（Mark of the Web 対策）
3. ファイル関連付けをする場合: 同梱の `register_assoc.ps1` を右クリック →「PowerShell で実行」
4. アンインストール: フォルダを削除するだけ（設定は `%APPDATA%\MDViewerPro` に残る）

### 検証項目（手動）

- サイレント インストール `/S` → ファイル・レジストリ・ARPN 登録確認
- インストール版 `MDViewerPro.exe` 起動 → ウィンドウ表示・設定保存先確認
- `.md` を関連付けて起動 → 既存インスタンスへ転送（プロセス 1 個）
- 設定 `%APPDATA%\MDViewerPro\settings.json` の生成・再起動復元
- システムテーマ（ライト/ダーク）取得
- PDF 書き出し（WebView2 PrintToPdf、A4 サイズ・余白確認）
- サイレント アンインストール `/S` → ファイル・キー・ショートカット除去、設定ディレクトリ保持確認
- SHA256 が実ファイルと一致

## Linux

```bash
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
cargo build --release -p md-viewer-pro
```

- WebKitGTK 4.1 が必要です（Ubuntu 22.04 / Debian 12 以降）。
- 配布は `.deb` / Flatpak を推奨。AppImage は WebKitGTK を同梱できず 70MB+ になります。
- PDF 書き出しは WebView2 PrintToPdf を使用（macOS 専用だった実装を Windows でも有効化。Linux は従来どおり印刷ダイアログ）。

## CI

`.github/workflows/build.yml` が macOS / Windows / Ubuntu で
コアテスト・リリースビルド・clippy を実行します。