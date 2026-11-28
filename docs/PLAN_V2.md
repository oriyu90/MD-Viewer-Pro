# v2.0.0 作業プラン — 太字・UIフォント・A4プレビュー・PDF余白・設定永続化

対象: `md-viewer-pro-rust`（Rust + Tauri 2）。基準版 β4.0（`26.4.0-beta.4.0`）。
本ドキュメントは実装前の現状分析・設計と、実装後に確定した検証結果を併記する。

---

## 0. 要求の整理

| # | ユーザー要求 | 受け入れ条件 |
|---|---|---|
| 1 | 「テキスト太字強調」設定をもっと太字に | 設定 ON で本文・エディタ・強調（strong）・見出しの実効 `font-weight` が明確に増える。OFF との差が数値で確認できる |
| 2 | v1.5.3 のような UI フォント。UI と本文でフォントがバラバラ | UI・本文・エディタが同じフォント設定（`font_family`）を共有し、v1.5.3 と同じフォールバック列になる。設定変更が 3 か所すべてに反映される |
| 3 | TXT編集 + A4 でプレビューの A4 全体が見えない | A4 表示時、プレビュー枠にページ全体（210×297mm）が収まるよう自動縮小する。ユーザーは拡大縮小（ズーム）でき、フィットに戻せる |
| 4 | PDF 書き出し設定の余白の初期値がアプリの余白設定になる | PDF ダイアログを開いた時点の 4 辺の値が `settings.margins`（A4余白設定）と一致する |
| 5 | 余白・フォント・サイズ・ウィンドウが再起動後も引き継がれる | 設定 JSON に保存され、起動時に読み戻して適用される。ウィンドウはサイズ・位置・最大化を復元する。終了経路（Cmd+Q / ウィンドウを閉じる / 強制終了直前の定期保存）で取りこぼさない |

安全設計の制約（common rules / ユーザー指示）:
互換性（設定ファイル・旧アプリと併存）、既存機能の維持、クラッシュ安全性、
メモリ安全性、日本語と英語の完全対応 UI。

---

## 1. 現状分析（実測）

### 1-1. 要求 1 — 太字設定が効いていない

- `crates/mdv-core/src/settings.rs` に `bold_mode` はある。設定ダイアログの
  `#set-bold` も `commitSettings()` で保存している。
- しかし `ui/css/app.css` は β3.0 で `body.bold-mode` の分岐を廃止し、
  `html, body` と `#doc` を `font-weight: 600` 固定にした。
  `ui/js/app.js` の `applySettings()` も `bold_mode` を DOM に反映していない。
- 結果、チェックボックスは保存されるが**見た目が一切変わらない**。
- 参考: v1.5.3 は `fw = "600" if bold_mode else "400"` を本文に適用していた
  （`reference/main_v1.5.3.py:5090`）。

### 1-2. 要求 2 — UI と本文のフォントが不一致

- `:root` の `--ui-font` は `-apple-system, BlinkMacSystemFont, "Hiragino Sans", ...`。
- `--doc-font` は `"Helvetica Neue", ...` で、`applySettings()` が
  `font_family` を `--doc-font` にだけ反映する。
- `#editor` は `--mono`（SF Mono / Menlo）固定。
- つまり UI・本文・エディタで 3 種類のフォント列になる。
- 参考: v1.5.3 は UI を `QApplication.setFont(QFont(ui_font_family))`、
  本文を `_css()` の `'<ui_font_family>', 'Helvetica Neue', '-apple-system',
  'Hiragino Kaku Gothic ProN', 'Noto Sans JP', sans-serif`、エディタを
  `'<ui_font_family>', monospace` にしており、**同じ設定値を共有**していた
  （`reference/main_v1.5.3.py:3929`, `5090-5098`, `5816-5823`）。

### 1-3. 要求 3 — TXT編集 + A4 でプレビューが切れる

- `body[data-page="a4"] #doc` は `width: 210mm` 固定（約 793.7 CSS px）。
- TXT編集では `#editor-pane` が 40%、プレビューが 60%。1280px 幅のウィンドウでは
  プレビューは約 768px しかなく、210mm が収まらない。`overflow: auto` のため
  右側が切れて「A4 の一部だけ」に見える。
- 縦も A4 は 297mm（約 1122.5px）あり、TXT編集時のプレビュー高さ（約 760px）には
  収まらない。
- ズーム機構は「スケール」スライダー（フォントサイズ 50〜150%）だけで、
  ページ自体を縮小する仕組みがない。

### 1-4. 要求 4 — PDF 余白の初期値が別物

- `fillPdfDialog()` は `s.pdf_margins`（既定 `[20,20,20,20]`）を初期値にしている。
- アプリの A4 余白は `s.margins`（既定 `[20,20,20,20]`、ユーザーは `[15,15,15,15]` を設定中）。
- v1.5.3 の `PdfExportDialog` は `a4_margins` をそのまま初期値にしていた
  （`reference/main_v1.5.3.py:3652-3688`）。Rust 版で退行している。

### 1-5. 要求 5 — 永続化の抜け

保存自体は `save_settings` で行われているが、以下が不足している。

1. **ウィンドウ復元がない**: `settings.window` は保存されるが、起動時に読んで
   サイズ・位置・最大化を適用する処理が無い。`tauri.conf.json` の
   `width/height/center` が毎回使われる。
2. **終了経路が 1 つだけ**: `WindowEvent::CloseRequested` でのみ
   `persist_window_state` を呼ぶ。Cmd+Q（`RunEvent::ExitRequested`）や
   終了時の `RunEvent::Exit` では保存されない。
3. **フロントの古い window 値で上書きされる**: JS の `save_settings` は
   起動時の `window` をそのまま送るため、リサイズ後に設定を変更すると
   古いウィンドウ値が保存され得る。
4. リサイズ・移動の途中経過が保存されない（強制終了で失われる）。

余白・フォント・サイズは `save_settings` 経由で保存されているが、
「保存されたことを利用者が確認できない」「起動時に確実に戻る」ことを
テストで担保する必要がある。

---

## 2. 設計

### 2-1. 要求 1 — 太字

CSS 変数で本文の太さを切り替える。

```css
:root { --doc-weight: 600; --doc-strong-weight: 800; --doc-heading-weight: 800; }
body.bold-mode { --doc-weight: 700; --doc-strong-weight: 900; --doc-heading-weight: 900; }
```

- `#doc`, `#editor` は `font-weight: var(--doc-weight)`。
- `.markdown-body strong, b` は `var(--doc-strong-weight)`。
- 見出しは `var(--doc-heading-weight)`。
- `applySettings()` で `document.body.classList.toggle("bold-mode", !!s.bold_mode)`。
- OFF でも strong は 800 にして、本文 600 との差を確保する（β3.0 の 700 は
  本文 600 とほぼ区別できなかった）。
- 数値は 100 刻み（可変フォントでなくても最近傍へ丸められる）。

### 2-2. 要求 2 — フォント統一

- 既定の `--ui-font` / `--doc-font` / `--editor-font` を v1.5.3 と同じ列にする:
  `"Helvetica Neue", -apple-system, "Hiragino Sans", "Hiragino Kaku Gothic ProN",
  "Noto Sans JP", sans-serif`。
- `applySettings()` は 1 つのフォント列を作り、`--ui-font` / `--doc-font` /
  `--editor-font` の 3 つに同じ値を入れる。
  - `--editor-font`: 選択フォント → `"SF Mono", Menlo, Monaco, monospace` の順。
- `#editor` の `font-family` を `var(--editor-font)` に変更。
- UI の文字サイズ（`--tb-fs` 等）は現状維持（v1.5.3 の UI 15pt 相当の見た目を保つ）。
- フォント設定の既定値 `Helvetica Neue` は v1.5.3 と同じなので変更しない。

### 2-3. 要求 3 — A4 プレビューのフィット & ズーム

**フィット計算**

- A4 の自然サイズを CSS px で持つ: `210mm = 793.70px`, `297mm = 1122.52px`
  （96dpi。`96 / 25.4` で換算）。
- プレビュー枠 `#doc-scroll` の `clientWidth/clientHeight` から余白 24px を引く。
- TXT編集時は **幅と高さの両方** に収まる係数
  `min(availW/793.7, availH/1122.5)`。
  それ以外のモードは幅フィット `min(1, availW/793.7)`。
- `[0.25, 1.0]` にクランプ（小さすぎる縮小で読めなくなるのを防ぐ）。
- ユーザーズーム倍率 `preview_zoom`（0.25〜4.0、既定 1.0）を掛けた実効倍率を
  `#doc` の CSS `zoom` に適用する。WKWebView（Safari 系）は `zoom` を
  レイアウト込みで扱うため、スクロール範囲・`scrollIntoView` が正しくなる。
- `zoom` は `#doc` にだけ掛ける（`#doc-scroll` の clientWidth は不変）。

**ズーム操作**

- プレビュー右下にフローティングの `#zoom-chip` を出す（A4 のときだけ）:
  `−` / 実効 % / `＋`。% を押すとフィット（100% 基準）へ戻す。
- `Cmd/Ctrl + ホイール` でプレビューを拡大縮小（`passive: false`）。
- メニューの「拡大 / 縮小 / 実際のサイズ」は従来どおりフォントスケール。
  プレビューズームは A4 専用の独立操作として扱う。
- 実効倍率をツールチップとトーストに表示（i18n）。

**再計算のタイミング**

- 起動時、設定変更、モード切替、ページ切替、レンダリング後、リサイズ時。
- リサイズは既存の `onViewportResize()` に相乗りする。
- PDF 書き出し・印刷の直前は `zoom: 1` に戻し、終了後に復元する
  （`body.pdf-export #doc { zoom: 1 !important; }` と `@media print` も同様）。

**永続化**

- `preview_zoom` を設定スキーマに追加（`serde(default)`、検証で 0.25〜4.0）。
  旧 JSON は未知キー無視・欠落は既定値なので互換。
- 変更は 400ms デバウンスで保存（ホイール連打で書き込みが増えない）。

### 2-4. 要求 4 — PDF 余白の初期値

- `fillPdfDialog()` の初期値を `s.margins` に変更。
- ダイアログ内に「アプリの A4 余白設定を初期値にしています」のヒントを出す
  （i18n 5 言語）。
- 書き出し時にユーザーが変更した値は従来どおり `pdf_margins` に保存する
  （次回の初期値には使わない。要求どおり常にアプリ余白から始める）。
- 余白の上限はダイアログの `max=60`、`Settings::validate` の `min(60)` と一致。

### 2-5. 要求 5 — 永続化

**Rust**

1. `Settings` に `preview_zoom: f64` を追加（既定 1.0）。
2. `capture_window_state(app, &mut Settings)` を追加:
   - 最大化中はサイズ・位置を上書きしない（最大化を解除したときの通常サイズを保つ）。
   - 非最大化時のみ `inner_size()`（物理 px）と `outer_position()`（物理 px）を保存。
   - `maximized` を保存。
3. `save_settings` に `AppHandle` を追加し、保存前に現在のウィンドウ状態を取り込む。
   → フロントの古い `window` 値で上書きされない。
4. `persist_window_state` を同じヘルパーに統一。
5. `apply_window_state(app)` を追加し、`setup` で適用:
   - サイズは `PhysicalSize`、位置は `PhysicalPosition`（保存時と同じ単位）。
   - 位置は接続中モニタの内側にあるときだけ復元（画面外に消えない）。
   - 最大化フラグを復元。
6. `RunEvent::ExitRequested` / `RunEvent::Exit` でも保存。
7. `WindowEvent::Resized` / `Moved` は 1.5 秒に 1 回までスロットル保存。

**フロント**

- `applySettings()` で余白・フォント・サイズ・太字・スケール・ページ・
  `preview_zoom` をすべて DOM に反映（既存 + 追加）。
- 設定変更は `refreshBootstrap` → `save_settings` の既存経路を維持。
- 起動時に `bootstrap.settings` をそのまま適用する（既存）。

**検証**

- Rust 単体テスト: `preview_zoom` のクランプ、未知キー互換、保存→再読込の往復。
- E2E セルフテスト: 余白・フォント・サイズ・太字・スケール・ズームを
  `save_settings` で書き、`~/.mdviewer/settings.json` を読み直して一致を確認。
  最後に元の設定へ戻す（利用者の設定を壊さない）。
- 起動復元は `apply_window_state` の単体テスト（純関数 `is_position_on_screen`）+
  実機で 2 回起動してサイズ一致を確認。

### 2-6. i18n（5 言語）

追加キー:

| キー | ja | en |
|---|---|---|
| `preview_zoom` | プレビュー倍率 | Preview zoom |
| `preview_zoom_in` | プレビューを拡大 | Zoom preview in |
| `preview_zoom_out` | プレビューを縮小 | Zoom preview out |
| `preview_zoom_fit` | ページ全体に合わせる | Fit page |
| `preview_zoom_reset` | フィットに戻す | Reset to fit |
| `preview_zoom_value` | プレビュー: {percent}% | Preview: {percent}% |
| `pdf_margins_from_app` | 現在の A4 余白設定を初期値にしています。 | Uses the current A4 margin settings as defaults. |
| `bold_hint` | オンにすると本文・強調・見出しがさらに太くなります。 | Makes body text, emphasis, and headings bolder. |

- de / fr / zh も同じキーを埋める。キー集合一致と en に日本語が無いことを
  セルフテストで検査する。

---

## 3. 安全設計

| 観点 | 対策 |
|---|---|
| 互換性 | 設定スキーマ v2 のまま。`preview_zoom` は `serde(default)` で旧 JSON を読める。`pdf_margins` は保存互換のため残す。UI の既存ショートカット・メニューは不変 |
| 既存機能 | 閲覧 / MD編集 / TXT編集 / 検索 / 目次 / クリップ / テーマ / PDF / HTML の経路は変更しない。ズームは `#doc` の `zoom` のみ |
| クラッシュ安全性 | 設定保存は従来の原子的書き込み（tmp → fsync → rename）。ウィンドウ復元は失敗しても起動を止めない（`let _ =`）。座標・サイズは有限値に検証 |
| メモリ安全性 | `unsafe` は既存の objc2 呼び出しのみ。新規の Objective-C 呼び出しなし |
| データ損失 | 設定保存は全体を読み書きする既存方式。セルフテストは元設定を復元。PDF 余白は書き出し時のみ `pdf_margins` に保存 |
| 画面外ウィンドウ | 復元位置がモニタ外なら位置だけ破棄し、サイズと最大化は適用 |

---

## 4. 実装タスク

1. `crates/mdv-core/src/settings.rs`: `preview_zoom` 追加・検証・テスト
2. `apps/desktop/src/commands.rs`: `capture_window_state` / `apply_window_state` /
   `save_settings` の AppHandle 化 / `persist_window_state` 統一
3. `apps/desktop/src/main.rs`: 起動時復元・`ExitRequested` / `Exit` /
   `Resized` / `Moved` の保存
4. `ui/css/app.css`: 太字変数・フォント変数・`zoom-chip`・印刷/PDF の zoom 無効化
5. `ui/js/app.js`: `bold-mode` 反映・フォント統一・A4 フィット/ズーム・
   PDF 余白初期値・永続化セルフテスト
6. `ui/index.html`: `zoom-chip` と PDF 余白ヒント
7. `ui/i18n.json`: 8 キー × 5 言語
8. `docs/`: 本プラン・QA レポート・README / RELEASE_NOTES 更新
9. 保守文書（private `common-rules-document`）更新
10. サイト（`studio-rizi`）更新・リリース

---

## 5. 検証計画

| 検証 | 方法 | 合格条件 |
|---|---|---|
| 単体テスト | `cargo test --workspace` | 全件成功（既存 34 件 + 追加） |
| 静的解析 | `cargo clippy --workspace --all-targets -- -D warnings` | 警告 0 |
| 書式 | `cargo fmt --check` | 差分なし |
| 太字 | セルフテストで `getComputedStyle(#doc).fontWeight` を ON/OFF 比較 | OFF=600 / ON=700、strong は 800/900 |
| フォント | セルフテストで `--ui-font` / `--doc-font` / `--editor-font` を比較 | 3 つが同じファミリ列を含む |
| A4 フィット | TXT編集 + A4 で `#doc` の実効サイズを測定 | `scrollWidth <= clientWidth + 1` かつ `scrollHeight <= clientHeight + 1`（TXT編集時） |
| ズーム | チップの ± と Cmd+ホイール、リセット | 倍率が変化し、フィットに戻る |
| PDF 余白 | `--dialog pdf` のスクリーンショット + セルフテスト | 4 辺が `settings.margins` と一致 |
| 永続化 | 設定保存 → JSON 読み直し / 2 回起動 | 余白・フォント・サイズ・太字・スケール・ズーム・ウィンドウが一致 |
| 実画面 | `--screenshot`（view/txt × free/a4 × ja/en） | 欠け・重なり・未翻訳なし |
| i18n | セルフテスト | 5 言語キー一致、en に日本語なし |
| 回帰 | 既存セルフテスト | 見出し・表・数式・Mermaid・TOC・保存往復・MD編集が PASS |

---

## 6. リリース手順（検証合格後）

1. バージョンを `2.0.0` へ（Cargo / tauri.conf.json / 表示 `v2.0.0`）。
2. `./scripts/package_macos.sh` で DMG を作成し SHA-256 を記録。
3. 開発リポジトリ（private `md-viewer-pro-rust`）へ commit / push。
4. 公開リポジトリ `oriyu90/MD-Viewer-Pro` の `v26-rust` へスナップショットを反映し、
   Release `v2.0.0`（Latest・prerelease ではない）を作成して DMG を添付。
5. `studio-rizi` の `website/projects/md-viewer-pro/` を 4 言語で更新し、
   `npm run build` / `npm run validate` / `npm run count-files` / `npm test` を通して push。
6. 保守文書（`common-rules-document/md-viewer-pro-rust.md`）を更新して push。

---

## 7. 実装結果（確定）

実装後の差分・検証結果は `docs/QA_REPORT.md` の v2.0.0 節に記録した。
全要求とも E2E / 単体テスト / スクリーンショットで PASS。

## 8. 実装メモ（実装後に確定した内容）

### 太字の数値

計画では ON 時の本文 700 としたが、600 → 700 では Helvetica Neue の太字
（Bold 700）に吸収され視認性が不十分なため **ON=800** に引き上げた。
OFF=600 / ON=800、強調 800→900、見出し 800→900。

### エディタのフォント

v1.5.3 はエディタも本文フォント（`'<family>', monospace`）を使っていたが、
プロポーショナルフォント（Helvetica Neue 等）ではガターとキャレット整合が
崩れるため、**等幅系のフォントを選択時のみ先頭に使う**方式にした
（`SF Mono`, Menlo, … を既定とする）。UI と本文は完全に同一の列を共有する。

### プレビューズームの適用範囲

- MD編集（contentEditable）は zoom ≠ 1 で WKWebView のキャレット / ヒットテストが
  ずれるため **zoom を適用しない**（チップも非表示）。閲覧・TXT編集のみ有効。
- 枠の寸法は `clientWidth/Height` ではなく `getBoundingClientRect()` を使う
  （スクロールバー出現 → fit 再計算の発振を避ける）。
- fit の高さ計算は A4 の上下余白 24px×2 も zoom で拡大されるため、
  `枠高さ - 32 - 48` を基準にする（幅は margin auto で 0 なので 32px の息のみ）。

### 永続化の保護

- `save_settings` は `recent` / `last_dir` / `last_pdf_dir` を Rust 側の現在値で
  保護する（フロントが古い値で上書きしない）。ウィンドウ状態は保存直前に実機から取得。
- `test_mode()`（`--selftest` / `--screenshot` / `--export-pdf`）ではウィンドウ状態を
  設定に取り込まない（テスト用寸法で利用者の settings.json を壊さない）。
- 最大化・フルスクリーン中は寸法を保存しない（解除後の通常サイズを守る）。
- 起動復元は `visible: false` でウィンドウを生成し、復元後に `show()` する
  （既定寸法のフラッシュを防ぐ。どの経路でも必ず show する）。

### 余白入力の防御

`-5` や `12.7` を直接送ると serde(u32) が Settings 全体の逆シリアル化に失敗し
**何も保存されない**ため、JS 側で `clampMm()`（0〜80 に切り詰め）を全入力に適用した。

### 版数表示

安定版の表示ラベルは `v2.0.0`（Rust `version_label` と JS `versionLabel` の
どちらも `v` + 生バージョンを返す）。機械版数は `2.0.0`、
`CFBundleShortVersionString` も `2.0.0`。DMG 名は `MDViewerPro-2.0.0-macOS.dmg`。
