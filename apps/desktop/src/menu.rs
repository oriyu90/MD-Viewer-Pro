//! ネイティブメニュー（macOS / Windows 対応）。

use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Runtime};

pub fn install<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        install_macos(app)
    }
    #[cfg(target_os = "windows")]
    {
        install_windows(app)
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        install_default(app)
    }
}

/// macOS 用メニュー（アプリメニュー、サービス、Dock 項目あり）
#[cfg(target_os = "macos")]
fn install_macos<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let app_menu = SubmenuBuilder::new(app, "MD Viewer Pro")
        .about(None)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;

    let file = SubmenuBuilder::new(app, "ファイル")
        .item(
            &MenuItemBuilder::with_id("new", "新規作成")
                .accelerator("CmdOrCtrl+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("new-window", "新規ウィンドウ")
                .accelerator("CmdOrCtrl+Shift+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("open", "開く…")
                .accelerator("CmdOrCtrl+O")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("save", "保存")
                .accelerator("CmdOrCtrl+S")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("save-as", "名前を付けて保存…")
                .accelerator("CmdOrCtrl+Shift+S")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("export-pdf", "PDFとして書き出し…").build(app)?)
        .item(&MenuItemBuilder::with_id("export-html", "HTMLとして書き出し…").build(app)?)
        .item(&MenuItemBuilder::with_id("print", "印刷…").accelerator("CmdOrCtrl+P").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("gdrive", "Google Drive へアップロード…").build(app)?)
        .item(&MenuItemBuilder::with_id("onedrive", "OneDrive へアップロード…").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("reveal", "Finderに表示").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("close", "ウインドウを閉じる")
                .accelerator("CmdOrCtrl+W")
                .build(app)?,
        )
        .build()?;

    let edit = SubmenuBuilder::new(app, "編集")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .separator()
        .item(&MenuItemBuilder::with_id("find", "検索…").accelerator("CmdOrCtrl+F").build(app)?)
        .build()?;

    let view = SubmenuBuilder::new(app, "表示")
        .item(
            &MenuItemBuilder::with_id("toggle-toc", "目次パネル")
                .accelerator("CmdOrCtrl+Shift+T")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("toggle-clip", "クリップパネル")
                .accelerator("CmdOrCtrl+Shift+C")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("zoom-in", "拡大").accelerator("CmdOrCtrl+Plus").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-out", "縮小").accelerator("CmdOrCtrl+-").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-reset", "実際のサイズ").accelerator("CmdOrCtrl+0").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("page-free", "フリー表示").build(app)?)
        .item(&MenuItemBuilder::with_id("page-a4", "A4文書").build(app)?)
        .build()?;

    let window = SubmenuBuilder::new(app, "ウインドウ")
        .minimize()
        .separator()
        .item(&MenuItemBuilder::with_id("guide", "使い方ガイド").accelerator("CmdOrCtrl+?").build(app)?)
        .item(&MenuItemBuilder::with_id("settings", "詳細設定…").accelerator("CmdOrCtrl+,").build(app)?)
        .build()?;

    let menu = MenuBuilder::new(app)
        .items(&[&app_menu, &file, &edit, &view, &window])
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}

/// Windows 用メニュー（ファイル/編集/表示/ツール/ヘルプ、アプリメニューなし）
#[cfg(target_os = "windows")]
fn install_windows<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let file = SubmenuBuilder::new(app, "ファイル(&F)")
        .item(
            &MenuItemBuilder::with_id("new", "新規作成(&N)")
                .accelerator("CmdOrCtrl+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("new-window", "新規ウィンドウ(&W)")
                .accelerator("CmdOrCtrl+Shift+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("open", "開く...(&O)")
                .accelerator("CmdOrCtrl+O")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("save", "保存(&S)")
                .accelerator("CmdOrCtrl+S")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("save-as", "名前を付けて保存...(&A)")
                .accelerator("CmdOrCtrl+Shift+S")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("export-pdf", "PDFとして書き出し...(&P)").build(app)?)
        .item(&MenuItemBuilder::with_id("export-html", "HTMLとして書き出し...(&H)").build(app)?)
        .item(&MenuItemBuilder::with_id("print", "印刷...(&P)").accelerator("CmdOrCtrl+P").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("gdrive", "Google Drive へアップロード...(&G)").build(app)?)
        .item(&MenuItemBuilder::with_id("onedrive", "OneDrive へアップロード...(&O)").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("reveal", "エクスプローラーで表示(&E)").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("close", "ウィンドウを閉じる(&C)")
                .accelerator("CmdOrCtrl+W")
                .build(app)?,
        )
        .build()?;

    let edit = SubmenuBuilder::new(app, "編集(&E)")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .separator()
        .item(&MenuItemBuilder::with_id("find", "検索...(&F)").accelerator("CmdOrCtrl+F").build(app)?)
        .build()?;

    let view = SubmenuBuilder::new(app, "表示(&V)")
        .item(
            &MenuItemBuilder::with_id("toggle-toc", "目次パネル(&T)")
                .accelerator("CmdOrCtrl+Shift+T")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("toggle-clip", "クリップパネル(&C)")
                .accelerator("CmdOrCtrl+Shift+C")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("zoom-in", "拡大(&I)").accelerator("CmdOrCtrl+Plus").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-out", "縮小(&O)").accelerator("CmdOrCtrl+-").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-reset", "実際のサイズ(&Z)").accelerator("CmdOrCtrl+0").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("page-free", "フリー表示(&F)").build(app)?)
        .item(&MenuItemBuilder::with_id("page-a4", "A4文書(&A)").build(app)?)
        .build()?;

    let tools = SubmenuBuilder::new(app, "ツール(&T)")
        .item(
            &MenuItemBuilder::with_id("settings", "詳細設定...(&S)")
                .accelerator("CmdOrCtrl+,")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("guide", "使い方ガイド(&G)").accelerator("CmdOrCtrl+?").build(app)?)
        .item(&MenuItemBuilder::with_id("default-apps", "既定のアプリ設定を開く(&D)").build(app)?)
        .build()?;

    let help = SubmenuBuilder::new(app, "ヘルプ(&H)")
        .item(&MenuItemBuilder::with_id("about", "MD Viewer Pro について(&A)").build(app)?)
        .item(&MenuItemBuilder::with_id("github", "GitHub リポジトリ(&G)").build(app)?)
        .build()?;

    let menu = MenuBuilder::new(app)
        .items(&[&file, &edit, &view, &tools, &help])
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}

/// 非 macOS/Windows 用のフォールバックメニュー
#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn install_default<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let file = SubmenuBuilder::new(app, "File")
        .item(
            &MenuItemBuilder::with_id("new", "New")
                .accelerator("CmdOrCtrl+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("new-window", "New Window")
                .accelerator("CmdOrCtrl+Shift+N")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("open", "Open...")
                .accelerator("CmdOrCtrl+O")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("save", "Save")
                .accelerator("CmdOrCtrl+S")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("save-as", "Save As...")
                .accelerator("CmdOrCtrl+Shift+S")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("export-pdf", "Export PDF...").build(app)?)
        .item(&MenuItemBuilder::with_id("export-html", "Export HTML...").build(app)?)
        .item(&MenuItemBuilder::with_id("print", "Print...").accelerator("CmdOrCtrl+P").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("gdrive", "Upload to Google Drive...").build(app)?)
        .item(&MenuItemBuilder::with_id("onedrive", "Upload to OneDrive...").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("reveal", "Show in Folder").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("close", "Close Window")
                .accelerator("CmdOrCtrl+W")
                .build(app)?,
        )
        .build()?;

    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .separator()
        .item(&MenuItemBuilder::with_id("find", "Find...").accelerator("CmdOrCtrl+F").build(app)?)
        .build()?;

    let view = SubmenuBuilder::new(app, "View")
        .item(
            &MenuItemBuilder::with_id("toggle-toc", "Table of Contents")
                .accelerator("CmdOrCtrl+Shift+T")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("toggle-clip", "Clip Panel")
                .accelerator("CmdOrCtrl+Shift+C")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("zoom-in", "Zoom In").accelerator("CmdOrCtrl+Plus").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-out", "Zoom Out").accelerator("CmdOrCtrl+-").build(app)?)
        .item(&MenuItemBuilder::with_id("zoom-reset", "Actual Size").accelerator("CmdOrCtrl+0").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("page-free", "Free View").build(app)?)
        .item(&MenuItemBuilder::with_id("page-a4", "A4 Document").build(app)?)
        .build()?;

    let window = SubmenuBuilder::new(app, "Window")
        .minimize()
        .separator()
        .item(&MenuItemBuilder::with_id("guide", "Guide").accelerator("CmdOrCtrl+?").build(app)?)
        .item(&MenuItemBuilder::with_id("settings", "Settings...").accelerator("CmdOrCtrl+,").build(app)?)
        .build()?;

    let menu = MenuBuilder::new(app)
        .items(&[&file, &edit, &view, &window])
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}
