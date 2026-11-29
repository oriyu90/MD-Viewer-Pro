#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod menu;
mod state;

use tauri::{Emitter, Manager};

use state::AppState;

fn selftest_mode() -> bool {
    std::env::args().any(|a| a == "--selftest")
}

fn main() {
    // Windows: AppUserModelID を早期に設定（タスクバーでのグループ分け・ジャンプリスト用）
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        use windows::core::PCWSTR;
        let app_user_model_id = "Yuki_Orita.MDViewerPro\0";
        let wide: Vec<u16> = app_user_model_id.encode_utf16().collect();
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide.as_ptr()));
        }
    }

    commands::mark_start();
    let initial_paths = commands::startup_paths();
    #[cfg(target_os = "macos")]
    let initial = initial_paths.first().cloned();

    let mut builder = tauri::Builder::default();

    // Windows: tauri-plugin-single-instance を最初のプラグインとして登録
    #[cfg(target_os = "windows")]
    {
        use tauri_plugin_single_instance::Builder as SingleInstanceBuilder;
        builder = builder.plugin(
            SingleInstanceBuilder::new()
                .callback(|app, argv, _cwd| {
                    // argv[0] は実行ファイルパス。共通パーサでフラグ除外・重複排除。
                    let paths = if argv.is_empty() {
                        Vec::new()
                    } else {
                        commands::startup_paths_from(&argv[1..])
                    };

                    let handle = app.clone();
                    let st = handle.state::<AppState>();

                    for path in paths {
                        let path_str = path.to_string_lossy().to_string();
                        if st.offer_path(path_str.clone()) {
                            let _ = handle.emit("open-path", path_str);
                        }
                    }

                    // 既存ウィンドウを表示・前面化・フォーカス
                    state::activate_main_window(&handle);
                })
                .build()
        );
    }

    let app = builder
        .manage(AppState::new())
        .setup(move |app| {
            menu::install(app.handle())?;

            // macOS: 既に起動中のインスタンスがあればファイルを渡して終了する。
            #[cfg(target_os = "macos")]
            {
                if state::forward_to_running_instance(&initial) {
                    std::process::exit(0);
                }
                state::start_instance_listener(app.handle().clone());
            }

            // 保存済みのウィンドウサイズ・位置・最大化を復元する。
            // スクリーンショット検証では毎回同じ大きさで撮るため復元しない。
            // （config で visible: false にしているため、どの経路でも必ず表示する）
            if commands::screenshot_args().is_none() {
                commands::apply_window_state(app.handle());
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
            }

            if let Some(shot) = commands::screenshot_args() {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(2600));
                    let _ = commands::take_screenshot(handle.clone(), shot.output.clone());
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    handle.exit(0);
                });
            }

            if std::env::args().any(|a| a == "--open-windows") {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let _ = commands::new_window(handle);
                });
            }

            if selftest_mode() {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1200));
                    let _ = handle.emit("selftest", ());
                });
                let handle2 = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    let p = crate::state::app_dir().join("selftest.json");
                    if !p.exists() {
                        let _ = std::fs::write(&p, r#"{"ok":false,"error":"timeout"}"#);
                    }
                    handle2.exit(2);
                });
            }

            // 起動引数のファイル。1 つ目は `bootstrap.initial` でフロントエンドが開く。
            // 2 つ目以降は UI の準備完了（ui_ready）後に流す（複数ファイル指定に対応）。
            // ここで直接 emit せず pending に積むことで、購読前の取りこぼしを防ぐ。
            if initial_paths.len() > 1 {
                let st = app.state::<AppState>();
                for path in initial_paths.iter().skip(1) {
                    st.offer_path(path.to_string_lossy().to_string());
                }
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            let _ = app.emit("menu", event.id().0.clone());
        })
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { .. } => {
                    let _ = commands::persist_window_state(window.app_handle());
                }
                // リサイズ・移動の途中経過も 1.5 秒に 1 回まで保存する。
                // 強制終了やクラッシュで最後の状態を失わないための保険。
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) => {
                    commands::persist_window_state_throttled(
                        window.app_handle(),
                        std::time::Duration::from_millis(1500),
                    );
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::open_path,
            commands::pick_file,
            commands::pick_save,
            commands::read_file_text,
            commands::render,
            commands::save_document,
            commands::save_text,
            commands::save_settings,
            commands::copy_text,
            commands::open_external,
            commands::reveal_path,
            commands::clips_get,
            commands::clip_add,
            commands::clip_remove,
            commands::fonts_list,
            commands::font_add,
            commands::font_remove,
            commands::themes_list,
            commands::open_themes_dir,
            commands::print_page,
            commands::export_pdf,
            commands::new_window,
            commands::system_theme_dark,
            commands::app_paths,
            commands::selftest_report,
            commands::ui_ready,
            commands::selftest_resize,
            commands::palette_for_theme,
            commands::take_screenshot,
            commands::open_default_apps_settings,
        ])
        .build(tauri::generate_context!())
        .expect("error while building MD Viewer Pro");

    app.run(|app_handle, event| {
        #[cfg(target_os = "macos")]
        match event {
            // Finder / `open` / 標準アプリ起動（ダブルクリック）から渡されたファイル。
            tauri::RunEvent::Opened { urls } => {
                let st = app_handle.state::<AppState>();
                for url in urls {
                    if let Ok(path) = url.to_file_path() {
                        let p = path.to_string_lossy().to_string();
                        // フロントエンドの購読前なら溜めておく（ui_ready で流れる）。
                        if st.offer_path(p.clone()) {
                            let _ = app_handle.emit("open-path", p);
                        }
                    }
                }
                // 既存ウィンドウが最小化・背面でも、開いた文書が見えるようにする。
                state::activate_main_window(app_handle);
            }
            // Dock アイコンの再クリック / Finder でアプリを選択したとき。
            tauri::RunEvent::Reopen { has_visible_windows, .. } => {
                let _ = has_visible_windows;
                state::activate_main_window(app_handle);
            }
            // Cmd+Q / アプリ終了。CloseRequested を通らない経路でも保存する。
            tauri::RunEvent::ExitRequested { .. } => {
                let _ = commands::persist_window_state(app_handle);
            }
            tauri::RunEvent::Exit => {
                let _ = commands::persist_window_state(app_handle);
            }
            _ => {}
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app_handle, event);
    });
}
