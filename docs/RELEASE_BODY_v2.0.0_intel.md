# MD Viewer Pro v2.0.0 Intel Edition

`v2.0.0` の Intel Mac 向けビルドです。公式の `MDViewerPro-2.0.0-macOS.dmg` は
arm64 のみだったため、同じ v2.0.0 のソースから x86_64 ネイティブバイナリをビルドしました。
機能・設定・UI は v2.0.0 と完全に同一です（Rosetta 不要）。

## ダウンロード

- **Intel Mac**: `MDViewerPro-2.0.0-macOS-Intel.dmg`（この Release に添付）
- **Apple Silicon Mac**: [v2.0.0 の `MDViewerPro-2.0.0-macOS.dmg`](https://github.com/oriyu90/MD-Viewer-Pro/releases/tag/v2.0.0) をご利用ください

| 項目 | 値 |
|---|---|
| アーキテクチャ | x86_64（Intel ネイティブ） |
| ファイルサイズ | 7,506,207 bytes |
| SHA-256 | `89773fa0776a3504bf92f8180df5cf1826ed6509318d6488f37cb9634ca6fcf0` |
| 動作環境 | macOS 11 以降（Intel Mac） |
| 署名 | ad-hoc 署名・未公証 |

## 変更点（配布・ビルドまわり）

- `scripts/package_macos.sh` に `--target <triple>` と `--universal` を追加。
  DMG 名にアーキテクチャ（`Intel` / `AppleSilicon` / `Universal`）を明記。
- README / ビルド手順 / リリースノートを実際のアーキテクチャに合わせて更新。
- `--universal` を使えば arm64 + x86_64 の fat バイナリ DMG も作成できます。
  Apple Silicon 版のソース（`v26-rust`）は変更していません。

## 検証

- `file` / `lipo -info`: `Mach-O 64-bit executable x86_64`
- `codesign --verify --deep --strict`: 通過
- `cargo test --workspace`: 34 passed / 0 failed
- `cargo clippy -p mdv-core -- -D warnings`: 警告なし
- アプリ内 `--selftest`: `ok: true`（描画・編集・保存・PDF 書き出し・設定の保存）
- サンプル Markdown の描画と、Finder からの通常起動を実機で確認

## 初回起動について

このビルドは **ad-hoc 署名・未公証** です。初回起動時に警告が出る場合は
「システム設定 → プライバシーとセキュリティ」で開くことを許可してください。
「壊れているため開けません」と出る場合は、DMG の中ではなく Applications へ
コピーした後に次を実行してから開いてください。

```bash
xattr -cr "/Applications/MD Viewer Pro.app"
```

---

# MD Viewer Pro v2.0.0 Intel Edition (English)

This is the Intel Mac build of `v2.0.0`. The official `MDViewerPro-2.0.0-macOS.dmg`
contained an arm64-only binary, so this release rebuilds the same v2.0.0 source as a
**native x86_64** binary. Features, settings and UI are identical to v2.0.0; Rosetta is
not required.

## Download

- **Intel Mac**: `MDViewerPro-2.0.0-macOS-Intel.dmg` (attached to this release)
- **Apple Silicon Mac**: use [`MDViewerPro-2.0.0-macOS.dmg` from v2.0.0](https://github.com/oriyu90/MD-Viewer-Pro/releases/tag/v2.0.0)

| Item | Value |
|---|---|
| Architecture | x86_64 (native Intel) |
| Size | 7,506,207 bytes |
| SHA-256 | `89773fa0776a3504bf92f8180df5cf1826ed6509318d6488f37cb9634ca6fcf0` |
| Requirements | macOS 11 or later (Intel Mac) |
| Signature | ad-hoc signed, not notarized |

## Build/distribution changes

- Added `--target <triple>` and `--universal` to `scripts/package_macos.sh`; DMG names now
  state the architecture (`Intel` / `AppleSilicon` / `Universal`).
- README, build instructions and release notes now match the shipped architectures.
- `--universal` can also produce a fat binary DMG with both arm64 and x86_64.
  The Apple Silicon source branch (`v26-rust`) is left untouched.

## Verification

- `file` / `lipo -info`: `Mach-O 64-bit executable x86_64`
- `codesign --verify --deep --strict`: passed
- `cargo test --workspace`: 34 passed / 0 failed
- `cargo clippy -p mdv-core -- -D warnings`: no warnings
- Built-in `--selftest`: `ok: true` (rendering, editing, save, PDF export, settings)
- Sample Markdown rendering and normal Finder launch verified on an Intel Mac

## First launch

This build is **ad-hoc signed and not notarized**. If macOS blocks it, allow it in
System Settings → Privacy & Security. If it reports the app as damaged, copy it to
Applications first (do not launch it from inside the DMG), then run:

```bash
xattr -cr "/Applications/MD Viewer Pro.app"
```
