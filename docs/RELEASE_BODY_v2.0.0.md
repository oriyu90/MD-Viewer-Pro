# MD Viewer Pro 2.0.0（安定版）

β4.0 からの安定版リリース。設定まわりの不満を 5 点解消した。

## 変更点

- **テキスト太字強調**設定が正しく反映されるようになりました。効果も引き上げています（本文 600→800、強調・見出し 800→900）。
- UI・本文のフォントをフォント設定に統一しました（v1.5.3 と同じフォールバック列）。エディタは等幅を維持します。
- TXT編集モードで、A4 プレビューがページ全体に自動でフィットするようになりました。プレビューは画面右下の倍率チップ、または Cmd + ホイールで拡大・縮小できます（% 表示を押すとフィットに戻ります）。
- PDF書き出しダイアログの余白が、現在の A4 余白設定を初期値とするようになりました（v1.5.3 と同じ挙動）。
- 余白・フォント・文字サイズ・スケール・太字強調・プレビュー倍率の各設定と、ウィンドウのサイズ・位置・最大化状態を保存し、再起動後も復元するようになりました。

## 修正

- 余白設定に負数や小数を入力すると設定全体が保存されない問題を防ぐ入力チェックを追加
- 最大化・フルスクリーン中にウィンドウの通常サイズを壊して保存する恐れを解消
- PDF書き出し後に書き出し用テーマの配色がアプリへ残る問題を解消
- 起動時に既定のウィンドウサイズが一瞬表示されてから復元サイズへ切り替わる問題を解消
- 画面外の座標が保存されていた場合にウィンドウが見えなくなる問題を防止

## 動作環境

- macOS 11 以降（Apple Silicon / Intel）

## 配布について

- 本ビルドは **ad-hoc 署名**で、公証（notarization）はされていません。
- 初回起動時にブロックされた場合は、「システム設定」→「プライバシーとセキュリティ」で開くことを許可してください。
- 「壊れているため開けません」と出る場合は `xattr -cr "/Applications/MD Viewer Pro.app"` を実行してから開いてください。

---

# MD Viewer Pro 2.0.0 (Stable)

Stable release following β4.0, resolving five configuration pain points.

## Changes

- The **Bold Text Emphasis** setting now actually works, and its effect is stronger (body 600→800, emphasis/headings 800→900).
- UI and body text now share the font setting, matching v1.5.3's font stack. The editor keeps a monospace face.
- In TXT Edit mode, the A4 preview now auto-fits the whole page. Zoom with the on-screen chip (bottom right) or Cmd + mouse wheel; click the percentage to return to fit.
- The PDF export dialog now defaults its margins to the app's current A4 margin settings (as in v1.5.3).
- Margins, font, font size, scale, the bold setting, preview zoom, and the window's size, position, and maximized state are now saved and restored after a restart.

## Fixes

- Guarded margin inputs so a negative or decimal value can no longer silently block all settings from saving.
- No longer overwrites the window's normal size while maximized or fullscreen.
- Restores the app palette after a PDF export that used a different theme.
- The window no longer flashes the default size before restoring its saved geometry.
- A stored off-screen position can no longer hide the window on restore.

## Requirements

- macOS 11 or later (Apple Silicon / Intel)

## Distribution Notes

- This build is **ad-hoc signed** and is not notarized.
- If macOS blocks the first launch, allow it under System Settings → Privacy & Security.
- If macOS reports the app as damaged, run `xattr -cr "/Applications/MD Viewer Pro.app"` and try again.
