# QA レポート — MD Viewer Pro β2.0（beta.2.0）

- 実施日: 2026-11-01
- 対象: `MDViewerPro-26.1.0-macOS.dmg`（SHA-256 `932238ab79b4f1bcc2f1ff45029c3ac6b348c6d41babb6370db04869969f9a2b`）
- 環境: Apple M3 Ultra / macOS 26.4 / arm64

## 1. テスト構成

| 層 | 内容 | 件数 | 結果 |
|---|---|---|---|
| 単体（Rust） | 描画・サニタイズ・見出し ID・設定・I/O・テーマ | 27 | PASS |
| E2E（実 WKWebView） | `--selftest`：描画 / TOC / 数式 / Mermaid / ハイライト / 開く / 保存往復 | 1 シナリオ | PASS |
| UI プレビュー | 同一 HTML/CSS/JS をブラウザで表示（閲覧・編集・A4・検索） | 4 画面 | PASS（目視） |
| 署名 | `codesign --verify --deep --strict` | 1 | PASS（ad-hoc） |

### 単体テスト内訳

```
crates/mdv-core
  doc.rs       5  （BOM/UTF-16/文字化け/バイナリ拒否/原子的保存/種別判定）
  render.rs   10  （見出しID/生HTML/重複ID/GFM表/タスク/サニタイズ/改行/数式図/コード/フロントマター）
  settings.rs  5  （既定値/検証/旧JSON/破損退避/原子的保存）
  theme.rs     4  （パレット/混色/アクセント正規化/ライト補正）
```

## 2. E2E セルフテスト結果（実測）

`--selftest` はアプリを実際に起動し、WKWebView 上でレンダリングして DOM を検査、
`~/.mdviewer/selftest.json` に結果を書き出す。

```json
{
  "ok": true,
  "version": "26.0.1",
  "title": "Self Test",
  "headings": 1,
  "frontMatter": 2,
  "tables": 2,
  "taskItems": 2,
  "codeBlocks": 1,
  "highlighted": 2,
  "katex": 1,
  "mermaidSvg": 1,
  "tocItems": 1,
  "i18nKeys": 157,
  "lang": "ja",
  "openedHeadings": 2,
  "openedToc": 2,
  "openedSourceBytes": 84,
  "savedBytes": 89,
  "savedHasAppend": true,
  "pdfBytes": 33661
}
```

確認できたこと:

- Markdown → HTML → サニタイズ → WebView 表示の全経路
- 見出し ID と TOC の生成（2 見出しで 2 項目）
- KaTeX による数式 1 件、Mermaid の SVG 1 件（オフライン）
- highlight.js によるキーワード着色 2 件
- ファイルを開く → 保存 → 読み直しの往復（追記が保持される）
- 5 言語 160 キーの読み込み
- PDF 直接書き出し（A4 1 ページ、34KB）
- MD編集のブロック単位反映（段落変更が原文へ反映され、見出しは保持）

## 3. 性能（実測）

| 指標 | v1.5.3（Python/Qt） | v26.0.1 | 改善 |
|---|---|---|---|
| 起動〜UI ready | 数秒（Windows 実機 8.5 秒） | **1,229 ms** | 約 8 倍 |
| プロセスツリー RSS | 約 300 MB | **112 MB** | 約 2.7 倍軽量 |
| 実行ファイル | —（PyInstaller バンドル） | **8.3 MB** | — |
| .app | — | **8 MB** | — |
| DMG | 約 175 MB | **5.9 MB** | 約 30 倍小さい |

計測方法: `scripts/measure.sh`（起動経過msは JS の `ui_ready`、RSS は起動 1.5 秒後に
プロセスツリーを再帰合算。入力は 120 見出し・表・コード・数式を含む約 40KB の Markdown）。

## 4. セキュリティ検証

| 項目 | 結果 |
|---|---|
| `<script>` / `<iframe>` / `onclick` / `onerror` / `javascript:` / `data:` | ammonia により除去（レビュー時のプローブで確認、回帰テストあり） |
| CSP | `default-src 'self'; script-src 'self'`（自前アセットのみ） |
| 任意パス書き込み | ダイアログ/起動引数で選んだパスの allowlist のみ許可 |
| 外部 URL | http/https/mailto のみ `open_external` で許可 |

## 4.5 UI 検査（実 WKWebView スナップショット）

`--screenshot` モードで実表示を PNG 化し、以下を確認・修正しました。

- 閲覧（ダーク/ライト）、A4、編集、起動ダイアログ、詳細設定、PDF 設定、検索、プラグインテーマ、クリップ
- 修正: 行番号の潰れ、目次のコントラスト、設定の文字サイズ行、PDF 設定ダイアログの未表示、
  ライトテーマの紙面化、PDF のページ境界での見出し切断、ページ下部の黒抜け
- 詳細: `docs/UI_REVIEW.md` / 画像: `docs/ui/*.png`

## 5. 未実施・未確認

- GUI の目視（印刷ダイアログ、ドラッグ＆ドロップ、Finder 関連付け、単一インスタンス転送）
  - 実行環境のディスプレイがスリープし、画面キャプチャが黒画像になるため
  - 代替: 実 WKWebView のセルフテスト + ブラウザプレビュー
- Windows / Linux ビルド
- 多人数環境での同時起動（単一インスタンスの競合）
- 大きいファイル（数 MB 超）での描画時間

## 6. 再現手順

```bash
cargo test --workspace
./scripts/package_macos.sh
./scripts/measure.sh
"dist/MD Viewer Pro.app/Contents/MacOS/md-viewer-pro" --selftest
cat ~/.mdviewer/selftest.json
codesign --verify --deep --strict "dist/MD Viewer Pro.app"
```

---

# QA レポート — MD Viewer Pro β4.0（26.4.0-beta.4.0）

- 実施日: 2026-11-08
- 環境: Apple M3 Ultra / macOS 26.4 / arm64 / Rust 1.99.1
- 対象の変更: 標準アプリ対応（要求 1）/ TXT 保存の維持（要求 2）/ ツールバー縦幅（要求 3）

## 1. テスト構成

| 層 | 内容 | 件数 | 結果 |
|---|---|---|---|
| 単体（Rust） | `cargo test --workspace`（doc/settings/render/theme + state の転送プロトコル） | 34 | PASS |
| 静的解析 | `cargo clippy --workspace --all-targets -- -D warnings` | — | 警告 0 |
| E2E（実 WKWebView） | `--selftest`（既存シナリオ + β4.0 の回帰検査） | 1 シナリオ | PASS |
| Info.plist | `plutil -lint` + 書類型の自動検証（`package_macos.sh`） | 1 | PASS |
| LaunchServices | `lsregister -dump` で claim を実測 | 3 書類型 + 1 UTI | PASS |
| 実機起動 | `open -a` で `.txt` / `.md` を開く、二重起動の転送 | 3 | PASS（目視） |

### 追加した単体テスト

```
mdv-core/doc.rs
  kind_identifiers_are_stable          （md/txt/yaml の識別子と prefers_plain_text）
  txt_extension_is_plain_text          （.txt / .TXT / 拡張子なし）
  kind_for_save_keeps_extension_...    （.txt へ保存しても Markdown へ化けない）
md-viewer-pro/state.rs
  instance_message_roundtrip_with_path （新形式 JSON）
  instance_message_activate_only       （{} / 空文字）
  legacy_raw_path_is_accepted          （旧形式の生パス）
  broken_json_does_not_panic           （壊れたメッセージで落ちない）
```

## 2. 要求 1 — 標準アプリとして開ける

### 原因（実測で特定）

1. Info.plist の書類型が 1 件だけで、`UTImportedTypeDeclarations` が無かった
   （旧 Python 版にあった宣言が Rust 版で失われていた）。
2. **`RunEvent::Opened` が起動直後（約 0ms）に発火し、フロントエンドの購読開始
   （`ui_ready` 実測 460ms）より前に emit していたため、イベントが捨てられていた。**
   `~/.mdviewer/opened.log` に時刻を記録して確認（Opened 0ms / ready 460ms）。
3. Dock 再オープン（`RunEvent::Reopen`）に未対応。
4. 起動引数の解析が「最初の非 `-` 引数」で、複数ファイルや `--flag value` に弱かった。

### 修正

- Info.plist を 3 書類型に分割（Markdown = Owner/Editor、Plain Text = Alternate/Editor、
  YAML = Alternate/Viewer）し、`UTImportedTypeDeclarations` で
  `net.daringfireball.markdown` を宣言。`CFBundleLocalizations`（ja/en）も追加。
- 起動直後のパスを `AppState::pending_paths` に溜め、`ui_ready` で流す方式に変更
  （転送・起動引数も同じ経路）。上限 64 件でメモリを保護。
- `RunEvent::Reopen` を追加し、Dock 再クリックでウィンドウを前面化。
- 転送メッセージを JSON 化（旧形式の生パスも受理）。読み取りは 64KiB 上限。
- 起動引数の解析を `startup_paths()` に集約（値付きフラグの値を誤認しない）。

### 実測結果

```
LS claims（dist/MD Viewer Pro.app を lsregister -f で登録後）
  Markdown Document   rank=Owner      roles=Editor   bindings=net.daringfireball.markdown, public.plain-text
  Plain Text Document rank=Alternate  roles=Editor   bindings=public.plain-text
  YAML Document       rank=Alternate  roles=Viewer   bindings=public.yaml, public.plain-text
  UTImportedTypeDeclaration: net.daringfireball.markdown（.md/.markdown, text/markdown）

open -a "MD Viewer Pro" /tmp/mdvp-open-test.txt
  → 起動し、タイトル "mdvp-open-test.txt — MD Viewer Pro"、本文表示、.txt 案内バー表示
起動中に open -a "MD Viewer Pro" /tmp/mdvp-open-test.md
  → プロセス数 1 のまま既存ウィンドウで .md を表示、.txt 案内バーが消える
```

## 3. 要求 2 — TXT の保存形式を維持

### 実装

- Rust の `DocKind::id()` を UI に返し、`.txt` を Markdown 文書として扱わない。
- 書式ツールバーの使用を `state.formatUsed` で記録（MD編集・TXT編集の両方）。
- `.txt` 文書で書式ツールバーを使った場合のみ、保存前に
  「.md で保存 / .txt のまま保存 / キャンセル」を確認するダイアログを表示。
- 書式ツールバーを使っていなければ、保存先・拡張子を一切変えない。
- 保存ダイアログの推奨名・フィルタを書類種別に合わせる（`.txt` なら Text 先頭）。
- `.txt` を開いている間は、保存形式の案内バーを表示（要求の可視化）。

### 実測結果（E2E）

```
txtKind=txt / txtFormatUsed=false / txtSaved=true
savedExt=txt / savedKind=txt / savedHasAppend=true
txtStillPlainAfterToolbar=true（書式ツールバー使用後も .txt 文書のまま）
txtHintVisible=true
```

## 4. 要求 3 — ツールバー縦幅

### 実装

- 基準値 = 従来の段階値 × 0.9（64.8 / 52.2 / 41.4 / 36.0px、書式バーも同率）。
- 縦幅係数 = `clamp(0.80 + 0.20 × (h − 360) / 540, 0.80, 1.00)`（単調増加・連続）。
- 実効高さは CSS の `calc(var(--tb-base) * var(--tb-scale))`。
  JS は `--tb-scale` だけを 180ms かけて ease-out で補間する。
- **CSS の `height` transition は使わない**: 実測でプログラム的リサイズ時に
  遷移が止まり、高さが更新されない事象を確認したため。
- **`requestAnimationFrame` も使わない**: この WebView では発火しない場合があり、
  リサイズ処理が二度と走らなくなる事象を確認したため `setTimeout` で間引く。
- リサイズ検知は `resize` イベント + `ResizeObserver` + 250ms ポーリングの三重化。

### 実測結果（E2E、実ウィンドウを 6 通りにリサイズして計測）

| 要求サイズ | 基準値 | 係数 | 期待値 | 実測値 | 判定 |
|---|---|---|---|---|---|
| 1280×900 | 64.8 | 0.988 | 64.0 | 64.0 | OK |
| 1280×700 | 64.8 | 0.916 | 59.3 | 59.3 | OK |
| 1280×500 | 64.8 | 0.841 | 54.5 | 54.5 | OK |
| 1000×900 | 52.2 | 0.987 | 51.5 | 51.5 | OK |
| 800×900 | 52.2 | 0.988 | 51.6 | 51.6 | OK |
| 600×900 | 36.0 | 0.988 | 35.6 | 35.6 | OK |

## 5. 日本語 / 英語の完全対応

- i18n キーを 160 → 186 に増やし、5 言語すべてでキー集合が一致。
- `index.html` の直書き文言（PDF 余白ラベル、設定の「テキスト」、検索 placeholder、
  書式ボタンの title、ドロップ案内など）を `data-i18n*` 化。
- JS 内の直書き（表の見出し・セル、リンク既定文字）も i18n 化。
- 実測: `i18nSameKeys=true` / `i18nEnJapaneseKeys=[]` / `i18nUiJapaneseInEn=false`。
- 実画面: 日本語・英語それぞれでツールバーと確認ダイアログを撮影して確認。

## 6. 回帰（既存機能）

E2E の既存シナリオはすべて PASS。

```
headings=1 frontMatter=2 tables=2 taskItems=2 codeBlocks=1 highlighted=2
katex=1 mermaidSvg=1 tocItems=1 openedToc=2
mdEditChanged=true mdEditKeptHeading=true pdfBytes=27250 savedHasAppend=true
```

## 7. 既知の制約

- `~/.mdviewer/selftest.json` の `tbMatrix` は `--selftest` 専用コマンド
  `selftest_resize` を使う（通常起動では ACL によりウィンドウ操作 API は無効）。
- 標準アプリの既定登録はユーザー操作（「このアプリケーションで開く」→
  「常にこのアプリで開く」）で確定する。`LSHandlerRank: Owner` は候補として
  最上位に出すための宣言であり、他アプリの既定を強制変更はしない。

---

# QA レポート — MD Viewer Pro v2.0.0（2.0.0）

- 実施日: 2026-11-28
- 対象: β4.0 (`e7538d8`) からの改修 5 項目（要求 1〜5）
- 環境: Apple Silicon / macOS / arm64, rustc 1.100.0

## 1. テスト構成

| 層 | 内容 | 件数 | 結果 |
|---|---|---|---|
| 単体（Rust） | 既存 34 + `preview_zoom` 検証 2 + ウィンドウ修復 1 + 画面内判定 2 | 40 | PASS |
| E2E（実 WKWebView） | `--selftest`：既存回帰 + v2.0.0 の 5 要求 | 1 シナリオ | PASS |
| 静的解析 | `cargo clippy --workspace --all-targets -- -D warnings` | - | 警告 0 |
| UI 実測 | `--screenshot` 4 画面（txt+A4 / view+A4 / PDFダイアログ / 設定ダイアログ） | 4 | PASS（目視） |
| 起動復元 | 実機で 2 回起動し CG ウィンドウbounds と settings.json を突合 | 1 | PASS |

## 2. 要求別の実測結果（E2E `selftest.json`）

### 要求 1 — テキスト太字強調

| 状態 | 本文 `#doc` | 強調 `--doc-strong-weight` | 見出し `--doc-heading-weight` |
|---|---|---|---|
| OFF | 600 | 800 | 800 |
| ON | 800 | 900 | 900 |

`boldDiffOk=true`。β3.0〜β4.0 ではチェックボックスを保存するだけで CSS へ反映されて
いなかった（見た目が不変）のが本修正で効くようになった。ON は v1.5.3 の
`fw = 600 if bold_mode else 400` と同じ 2 段階の跳ね上がり。

### 要求 2 — フォント統一

```
uiFont == docFont: true（fontUnified=true）
docFont に設定フォント "Helvetica Neue" を含む: true
editorFont: "SF Mono", ui-monospace, Menlo, Monaco, "Courier New", monospace
```

UI・本文は `--ui-font` / `--doc-font` に同じ列を適用。既定列は v1.5.3 の
`_css()` と同じ順（Helvetica Neue → -apple-system → Hiragino Sans →
Hiragino Kaku Gothic ProN → Noto Sans JP → sans-serif）。エディタは
v1.5.3 同様の等幅系を維持（キャレット・ガター整合のため）。

### 要求 3 — TXT編集 + A4 のページ全体表示

| 計測値 | 値 |
|---|---|
| プレビュー枠 | 768.0 × 728.8 px |
| A4 ページ実効寸法 | 458.7 × 648.8 px |
| 適用 zoom | 0.578（fit 0.578 × ユーザー 1.0） |
| 幅が収まる | true |
| 高さが収まる | true |

チップ操作: 拡大 → `preview_zoom=1.5`、リセット → `1.0`、チップ表示 `true`。
スクリーンショット（`txt-a4-doc.png`）でもチップに 60% と表示され、
ページ全体（フロントマターから末尾）が 1 画面に収まっていることを目視確認。

設計メモ:
- fit 係数は TXT編集では `min(幅比, 高さ比)`、閲覧 / MD編集では幅のみ。いずれも 1.0 上限。
- `zoom` は `#doc` のみに適用（`#doc-scroll` の寸法は不変）。枠の寸法は
  `getBoundingClientRect()` で取得し、スクロールバー出現との発振を避けた。
- MD編集（contentEditable）は zoom ≠ 1 でキャレット座標がずれるため
  zoom を適用しない（安全設計）。閲覧・TXT編集のみ。
- PDF 書き出し / 印刷は `body.pdf-export #doc { zoom: 1 !important }` と
  `@media print` で必ず zoom 1 になり、`paginateForPdf` の実測に影響しない。

### 要求 4 — PDF書き出しの余白の初期値

```
margins=[9,11,13,15] を設定 → fillPdfDialog() → 入力値 "9,11,13,15"（pdfMarginFromApp=true）
```

スクリーンショット（`dialog-pdf.png`）でも実設定 [15,15,15,15] が初期表示され、
「現在の A4 余白設定を初期値にしています。」のヒントが見える。
`pdf_margins` は書き出し時に使った値の記録としてのみ保存し、初期値には使わない。

### 要求 5 — 設定の永続化

E2E で保存 → `save_settings` 返却の bootstrap で読み戻し、すべて一致:

```
persistFont=true persistFontSize=true persistBold=true persistScale=true
persistMargins=true persistZoom=true persistPage=true
```

Rust 単体テストで `preview_zoom` のクランプ / NaN 安全化 / 旧 JSON 互換 /
ウィンドウ異常値修復 / 保存→再読込の往復を検証（`settings.rs` テスト 5 件追加）。

実機起動復元: settings.json の `window {961,955,959,31}` で起動 → CGWindowList の
実ウィンドウ bounds が `X:959 Y:31 W:961 H:955` と完全一致。起動テストの前後で
settings.json に差分なし（テストモードではウィンドウ状態を書かない）。

追加の永続化経路:
- `save_settings` は保存直前に実ウィンドウ状態を取り込む（フロントの古い値で上書きしない）
- `RunEvent::ExitRequested` / `Exit` でも保存（Cmd+Q 以外の終了経路）
- `Resized` / `Moved` は 1.5 秒スロットルで保存（強制終了に備える）
- `recent` / `last_dir` / `last_pdf_dir` は Rust 側管理値として保護

## 3. 修正した潜在的欠陥（設計レビューで検出）

| 深刻度 | 内容 | 対策 |
|---|---|---|
| 高 | 余白入力に負数・小数（`-5`, `12.7`）を入れると serde(u32) が全体の逆シリアル化に失敗し、設定が何も保存されない | JS で `clampMm()`（0〜80 へ切り捨て）を全余白入力に適用 |
| 高 | 最大化・フルスクリーン中の保存で通常サイズを巨大値に上書きする恐れ | `capture_window_state` で最大化 / フルスクリーン時は寸法を保存しない |
| 中 | テスト・スクリーンショット起動が利用者の settings.json のウィンドウ値を書き換える | `test_mode()`（--selftest / --screenshot / --export-pdf）では取り込まない |
| 中 | PDF 書き出し後、書き出し用テーマがアプリ UI に残る | `finally` で `applyPalette(state.boot)` で復元 |
| 中 | 起動時に既定 1280×900 が一瞬見えてから復元寸法へ跳ぶ | `visible: false` で生成し、復元後に `show()` |
| 低 | 画面外座標の復元でウィンドウが消える | `available_monitors` の内側判定（左上 40px 余保護）を追加 |

## 4. 回帰（β4.0 機能）

`--selftest` の既存検査はすべて PASS（txt 保存維持・書式ツールバー後も .txt・
ツールバー高さ行列 allOk・見出し / 表 / 数式 / Mermaid / TOC / MD編集逆変換 /
PDF 書き出し / i18n 5 言語 194 キー一致・en に日本語なし）。

## 5. 既知の制約

- `cargo fmt --check` は本リポジトリ全体で既存の差分を報告する（rustfmt 1.100 の
  style 変更による。β4.0 のベースラインでも同様で、本改修の新規コードは整形済み）。
- リリースビルド時に `rust-objcopy` が libLLVM.dylib 不在で警告を出す（ツールチェーン
  側の環境問題で、生成物には影響なし）。
- リサイズ中のスロットル保存は実機のドラッグ操作で直接は検証していない
  （`CloseRequested` / `ExitRequested` 経路と同一のコードパス + 単体テストで担保）。
- MD編集 + A4 では前述の理由でプレビューズームを無効化している（閲覧 / TXT編集のみ）。
