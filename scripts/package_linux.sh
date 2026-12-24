#!/usr/bin/env bash
# Build and package MD Viewer Pro (Linux / Debian .deb).
# Usage: scripts/package_linux.sh [--skip-build]
#
# 前提: cargo build に必要な -dev パッケージ
#   libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev librsvg2-dev patchelf
#   (sudo なし環境では PKG_CONFIG_* で sysroot を指すこと。docs/PLAN_LINUX.md 参照)
# アイコン生成に ImageMagick (magick/convert) が必要。ない場合は 1024px 原画のみ配置する。
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(python3 -c 'import json;print(json.load(open("apps/desktop/tauri.conf.json"))["version"])')"
BIN="md-viewer-pro"
PKG="md-viewer-pro"
ARCH="amd64"
DIST="$ROOT/dist"
STAGE="$DIST/deb-root"
DEB="$DIST/MDViewerPro-$VERSION-linux-$ARCH.deb"
APP_ID="com.oriyu90.mdviewerpro"

export PATH="$HOME/.cargo/bin:$PATH"

if [[ "${1:-}" != "--skip-build" ]]; then
  echo "==> cargo build (release)"
  cargo build --release -p md-viewer-pro
fi
[[ -x "target/release/$BIN" ]] || { echo "binary not found: target/release/$BIN" >&2; exit 1; }

echo "==> assembling $STAGE"
rm -rf "$STAGE"
mkdir -p "$STAGE/usr/bin" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/doc/$PKG" \
         "$STAGE/usr/share/icons/hicolor/scalable/apps" \
         "$STAGE/DEBIAN"

cp "target/release/$BIN" "$STAGE/usr/bin/$BIN"
chmod 755 "$STAGE/usr/bin/$BIN"
cp "linux/$APP_ID.desktop" "$STAGE/usr/share/applications/$APP_ID.desktop"
cp LICENSE "$STAGE/usr/share/doc/$PKG/copyright"

# アイコン: 原画 1024x1024 から hicolor の各サイズを生成する。
ICON_SRC="apps/desktop/icons/icon.png"
if command -v magick >/dev/null 2>&1; then CONVERT="magick"; elif command -v convert >/dev/null 2>&1; then CONVERT="convert"; else CONVERT=""; fi
if [[ -n "$CONVERT" ]]; then
  for size in 16 24 32 48 64 128 256 512; do
    dir="$STAGE/usr/share/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir"
    "$CONVERT" "$ICON_SRC" -resize "${size}x${size}" "$dir/$APP_ID.png"
  done
else
  echo "==> warning: ImageMagick not found; installing original 1024px icon only" >&2
  dir="$STAGE/usr/share/icons/hicolor/1024x1024/apps"
  mkdir -p "$dir"
  cp "$ICON_SRC" "$dir/$APP_ID.png"
fi

# 実行時依存: バイナリの直接 NEEDED から Debian パッケージ名を引く。
# dpkg-shlibdeps が使える環境では実測で上書きする（debian/control を一時参照させる）。
DEPENDS="libwebkit2gtk-4.1-0 (>= 2.40), libjavascriptcoregtk-4.1-0, libgtk-3-0t64, libsoup-3.0-0, libcairo2, libgdk-pixbuf-2.0-0, libglib2.0-0t64, libwayland-client0, libdbus-1-3"
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
  mkdir -p "$STAGE/debian"
  cat > "$STAGE/debian/control" <<CONTROL
Source: $PKG
Package: $PKG
Version: $VERSION
Architecture: $ARCH
Maintainer: Yuki_Orita
Description: temporary for dpkg-shlibdeps
CONTROL
  GENERATED="$(cd "$STAGE" && dpkg-shlibdeps -O "usr/bin/$BIN" 2>/dev/null | sed -n 's/^shlibs:Depends=//p' || true)"
  rm -rf "$STAGE/debian"
  if [[ -n "${GENERATED:-}" ]]; then
    DEPENDS="$GENERATED"
    echo "==> Depends (from dpkg-shlibdeps): $DEPENDS"
  fi
fi

cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: $PKG
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCH
Maintainer: Yuki_Orita
Depends: $DEPENDS
Description: MD Viewer Pro — fast native Markdown viewer/editor
 A lightweight Markdown viewer and editor built with Rust and Tauri 2.
 Renders GFM with syntax highlighting, offline KaTeX math and Mermaid
 diagrams; offers MD/TXT editing with live preview, TOC, themes, and
 HTML/PDF export.
CONTROL

cat > "$STAGE/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
# Desktop / MIME / アイコンキャッシュは存在する場合のみ更新する（失敗しても導入を妨げない）。
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database /usr/share/mime >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q /usr/share/icons/hicolor || true
fi
exit 0
POSTINST

cat > "$STAGE/DEBIAN/prerm" <<'PRERM'
#!/bin/sh
set -e
exit 0
PRERM
chmod 755 "$STAGE/DEBIAN/postinst" "$STAGE/DEBIAN/prerm"
# postinst でのキャッシュ更新は冪等なので、削除時も同じ更新で足りる。
cp "$STAGE/DEBIAN/postinst" "$STAGE/DEBIAN/postrm"
chmod 755 "$STAGE/DEBIAN/postrm"

echo "==> verifying desktop entry"
if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$STAGE/usr/share/applications/$APP_ID.desktop"
fi

echo "==> building $DEB"
rm -f "$DEB"
dpkg-deb --build --root-owner-group "$STAGE" "$DEB" >/dev/null

if command -v sha256sum >/dev/null 2>&1; then
  sha256sum "$DEB" | awk '{print $1}' > "$DEB.sha256"
fi

echo "==> done"
ls -lh "$DEB"
dpkg-deb --info "$DEB" | sed -n '1,20p'
