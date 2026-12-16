# MD Viewer Pro v2.0.0 — macOS Intel 版の追加（2026-12-16）

`v2.0.0` の Release に macOS Intel（x86_64）版を追加したときの告知文です。
実際の Release 本文は macOS / Windows の全体表を含むため、このファイルは
macOS 部分の控えとして扱います（本文の一次情報は GitHub Releases）。

## 日本語

macOS 版は Apple Silicon（arm64）と Intel（x86_64）の 2 種類になりました。
同じ v2.0.0 のソースからビルドしており、機能・設定・UI は同一です。

| Mac | ファイル | アーキテクチャ |
| --- | --- | --- |
| Apple Silicon（M1 以降） | `MDViewerPro-2.0.0-macOS.dmg` | arm64 |
| Intel（Core i5 / i7 / i9 など） | `MDViewerPro-2.0.0-macOS-Intel.dmg` | x86_64（Rosetta 不要） |

- 追加資産: 7,505,661 bytes / SHA-256
  `e6e3f0c8778772788f3eb349e72d681b569693be71d7d59e8d110b7f112bc9a5`
- 検証: Intel Core i5-7360U / macOS 13.7.8 で起動・閲覧・MD編集・TXT編集・
  PDF書き出し・設定復元・Finder 起動を確認。
- 署名: ad-hoc・未公証。初回起動は「システム設定 → プライバシーとセキュリティ」で許可。
  「壊れているため開けません」と出る場合は Applications へ移してから
  `xattr -cr "/Applications/MD Viewer Pro.app"` を実行してください。

## English

macOS builds are now available for both Apple Silicon (arm64) and Intel (x86_64),
built from the same v2.0.0 source with identical features and settings.

- `MDViewerPro-2.0.0-macOS.dmg` — Apple Silicon (M1 or later)
- `MDViewerPro-2.0.0-macOS-Intel.dmg` — Intel (Core i5/i7/i9), no Rosetta required

SHA-256: `e6e3f0c8778772788f3eb349e72d681b569693be71d7d59e8d110b7f112bc9a5`.
Ad-hoc signed and not notarized; allow it in System Settings → Privacy & Security on
first launch. If macOS reports the app is damaged, move it to Applications and run
`xattr -cr "/Applications/MD Viewer Pro.app"`.
