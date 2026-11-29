//! Tauri コマンド層。UI から呼べる操作はここに集約し、権限は capability で絞る。

use std::path::{Path, PathBuf};

use mdv_core::doc::{self, Document};
use mdv_core::render::{render_markdown, RenderOptions, Rendered};
use mdv_core::settings::{self, Settings};
use mdv_core::theme::{self, effective_accent, effective_heading, hex_is_dark, palette_for, Palette, ThemeMode};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::state::{self, AppState, OpenDocument, MAX_CLIPS, MAX_CLIP_LEN};

fn version_label(v: &str) -> String {
    if let Some(pos) = v.find("-alpha.") {
        return format!("α{}", &v[pos + 7..]);
    }
    if let Some(pos) = v.find("-beta.") {
        return format!("β{}", &v[pos + 6..]);
    }
    // 安定版は v2.0.0 の形で表示する（JS 側 versionLabel と同じ）。
    format!("v{v}")
}

#[derive(Serialize)]
pub struct Paths {
    pub config: String,
    pub themes: String,
    pub fonts: String,
    pub clips: String,
}

#[derive(Serialize)]
pub struct Bootstrap {
    pub version: String,
    pub version_label: String,
    pub settings: Settings,
    pub palette: Palette,
    pub accent: String,
    pub heading: String,
    pub dark: bool,
    pub fonts: Vec<String>,
    pub themes: Vec<ThemeInfo>,
    pub recent: Vec<String>,
    pub paths: Paths,
    pub platform: String,
    pub default_fonts: Vec<String>,
    pub selftest_fixture: Option<String>,
    pub screenshot: Option<ScreenshotArgs>,
    pub pdf_export: Option<(String, String)>,
    pub dialog: Option<String>,
    pub initial: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ScreenshotArgs {
    pub output: String,
    pub mode: String,
    pub theme: String,
    pub page: String,
}

#[derive(Serialize, Clone)]
pub struct ThemeInfo {
    pub name: String,
    pub accent: String,
    pub dark: bool,
}

#[derive(Serialize)]
pub struct OpenedDoc {
    pub path: Option<String>,
    pub source: String,
    pub kind: String,
    pub readonly: bool,
    pub warning: Option<String>,
    pub rendered: Rendered,
}

fn dark_now() -> bool {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
        {
            return String::from_utf8_lossy(&out.stdout).to_lowercase().contains("dark");
        }
        false
    }
    #[cfg(target_os = "windows")]
    {
        // HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme
        // 1 = Light, 0 = Dark
        use std::process::Command;
        if let Ok(out) = Command::new("reg")
            .args(["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "/v", "AppsUseLightTheme"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&out.stdout);
            // 出力例: "    AppsUseLightTheme    REG_DWORD    0x1"
            for line in stdout.lines() {
                if line.contains("AppsUseLightTheme") {
                    if let Some(tok) = line.split_whitespace().last() {
                        let hex = tok.trim_start_matches("0x").trim_start_matches("0X");
                        if let Ok(v) = u32::from_str_radix(hex, 16) {
                            return v == 0; // 0 = Dark, 1 = Light
                        }
                    }
                }
            }
        }
        // 失敗時はダークをデフォルトとする
        true
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        true
    }
}

fn plugin_palettes() -> std::collections::BTreeMap<String, Palette> {
    let mut out = std::collections::BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(state::themes_dir()) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let Some(obj) = v.as_object() else { continue };
        let mut map = std::collections::BTreeMap::new();
        for (k, val) in obj {
            if let Some(s) = val.as_str() {
                map.insert(k.clone(), s.to_string());
            }
        }
        let name = obj
            .get("name")
            .and_then(|n| n.as_str())
            .map(|s| s.to_string())
            .or_else(|| p.file_stem().map(|s| s.to_string_lossy().to_string()))
            .unwrap_or_default();
        if let Some(pal) = theme::palette_from_map(&map) {
            out.insert(name, pal);
        }
    }
    out
}

fn build_palette(s: &Settings) -> (Palette, String, String, bool) {
    let plugins = plugin_palettes();
    let (base, dark) = match s.theme.as_str() {
        "light" => (theme::light_palette(), false),
        "system" => {
            let d = dark_now();
            (palette_for(ThemeMode::System, d), d)
        }
        "dark" => (theme::dark_palette(), true),
        name => match plugins.get(name) {
            Some(p) => (p.clone(), hex_is_dark(&p.bg)),
            None => (theme::dark_palette(), true),
        },
    };
    let accent = effective_accent(&s.accent_color, dark);
    let heading = effective_heading(&accent, dark, if dark { "#c0c0c0" } else { "#000000" });
    let mut p = base;
    p.accent = accent.clone();
    p.heading = heading.clone();
    p.select = theme::mix_hex(&accent, &p.bg, 0.72);
    (p, accent, heading, dark)
}

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Bootstrap {
    let s = state.settings.lock().unwrap().clone();
    let (palette, accent, heading, dark) = build_palette(&s);
    let themes = read_themes();
    Bootstrap {
        version: env!("CARGO_PKG_VERSION").to_string(),
        version_label: version_label(env!("CARGO_PKG_VERSION")),
        settings: s,
        palette,
        accent,
        heading,
        dark,
        fonts: state.fonts.lock().unwrap().clone(),
        themes,
        recent: Vec::new(),
        paths: Paths {
            config: state::app_dir().to_string_lossy().to_string(),
            themes: state::themes_dir().to_string_lossy().to_string(),
            fonts: state::fonts_dir().to_string_lossy().to_string(),
            clips: state::clips_path().to_string_lossy().to_string(),
        },
        selftest_fixture: selftest_fixture(),
        screenshot: screenshot_args(),
        pdf_export: pdf_export_args(),
        dialog: dialog_arg(),
        initial: startup_paths()
            .into_iter()
            .next()
            .map(|p| p.to_string_lossy().to_string()),
        platform: std::env::consts::OS.to_string(),
        default_fonts: default_fonts_list(),
    }
}

fn dialog_arg() -> Option<String> {
    arg_value("--dialog")
}

fn pdf_export_args() -> Option<(String, String)> {
    let i = flag_index("--export-pdf")?;
    let args = std::env::args().collect::<Vec<_>>();
    Some((args.get(i + 1)?.clone(), args.get(i + 2)?.clone()))
}

/// 値を取るフラグ。直後の値を「ファイルパス」と誤認しないために使う。
const VALUE_FLAGS: &[&str] = &[
    "--screenshot",
    "--mode",
    "--theme",
    "--page",
    "--dialog",
    "--export-pdf",
];

fn flag_index(flag: &str) -> Option<usize> {
    std::env::args().position(|a| a == flag)
}

fn arg_value(flag: &str) -> Option<String> {
    let i = flag_index(flag)?;
    std::env::args().nth(i + 1)
}

/// プラットフォーム別の既定フォント一覧。
fn default_fonts_list() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        vec![
            "Yu Gothic UI".into(),
            "Yu Gothic".into(),
            "Meiryo UI".into(),
            "Segoe UI".into(),
            "MS Gothic".into(),
            "Noto Sans JP".into(),
            "Times New Roman".into(),
        ]
    }
    #[cfg(target_os = "macos")]
    {
        vec![
            "Helvetica Neue".into(),
            "Hiragino Sans".into(),
            "Hiragino Mincho ProN".into(),
            "IPAmj明朝".into(),
            "Source Han Serif".into(),
            "Times New Roman".into(),
        ]
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        vec![
            "Helvetica Neue".into(),
            "Noto Sans".into(),
            "DejaVu Sans".into(),
            "Liberation Sans".into(),
            "Times New Roman".into(),
        ]
    }
}

/// 起動引数から開くべきファイルを列挙する（共用パーサー）。
///
/// - `-psn_0_1234`（LaunchServices が付ける）や `--flag` 自体は除外
/// - 値を取るフラグの直後の値も除外
/// - 存在するファイルだけを、指定順で返す（重複は除去）
pub fn startup_paths_from(args: &[String]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if a.starts_with('-') {
            // `--flag=value` 形式は値が同じ要素に入っているので読み飛ばし不要。
            skip_next = !a.contains('=') && VALUE_FLAGS.contains(&a.as_str());
            continue;
        }
        let p = PathBuf::from(a);
        if p.is_file() && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// 起動引数から開くべきファイルを列挙する（環境引数版）。
pub fn startup_paths() -> Vec<PathBuf> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    startup_paths_from(&args)
}

pub fn screenshot_args() -> Option<ScreenshotArgs> {
    flag_index("--screenshot")?;
    let output = arg_value("--screenshot")?;
    let get = |flag: &str, default: &str| -> String {
        arg_value(flag).unwrap_or_else(|| default.to_string())
    };
    Some(ScreenshotArgs {
        output,
        mode: get("--mode", "view"),
        theme: get("--theme", "dark"),
        page: get("--page", "free"),
    })
}

fn selftest_fixture() -> Option<String> {
    if !std::env::args().any(|a| a == "--selftest") {
        return None;
    }
    let dir = std::env::temp_dir();
    let path = dir.join("mdvp-selftest.md");
    let body = "# 自動作成ドキュメント\n\nこれはセルフテスト用の本文です。\n\n## 節\n\n- 箇条書き\n- 二つ目\n\n| 列A | 列B |\n|---|---|\n| 1 | 2 |\n";
    std::fs::write(&path, body).ok()?;
    // β4.0: .txt の保存経路を検証するためのプレーンテキスト見本。
    let txt = dir.join("mdvp-selftest.txt");
    std::fs::write(&txt, "プレーンテキストの行1\n行2\n").ok()?;
    Some(path.to_string_lossy().to_string())
}

fn open_document(state: &AppState, label: &str, path: &Path) -> Result<OpenedDoc, String> {
    let (mut d, warning) = Document::from_path(path).map_err(|e| e.to_string())?;
    d.bump();
    let s = state.settings.lock().unwrap().clone();
    let rendered = render_markdown(&d.source, RenderOptions {
        hard_breaks: s.hard_breaks,
        allow_raw_html: true,
    });
    state.approve(path);
    let out = OpenedDoc {
        path: Some(path.to_string_lossy().to_string()),
        source: d.source.clone(),
        // 拡張子から確定した種別をそのまま返す（.txt を Markdown 扱いしない）。
        kind: d.kind.id().to_string(),
        readonly: d.readonly,
        warning,
        rendered,
    };
    state.doc.lock().unwrap().insert(
        label.to_string(),
        OpenDocument { path: Some(path.to_path_buf()), source: d.source.clone(), dirty: false },
    );
    Ok(out)
}

#[tauri::command]
pub fn open_path(state: State<'_, AppState>, window: WebviewWindow, path: String) -> Result<OpenedDoc, String> {
    let mut s = state.settings.lock().unwrap().clone();
    let p = PathBuf::from(&path);
    if let Some(dir) = p.parent() {
        s.last_dir = dir.to_string_lossy().to_string();
    }
    s.recent.retain(|r| r != &path);
    s.recent.insert(0, path.clone());
    s.recent.truncate(12);
    *state.settings.lock().unwrap() = s.clone();
    let _ = settings::save(&s);
    if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
        let _ = window.set_title(&format!("{name} — MD Viewer Pro {}", version_label(env!("CARGO_PKG_VERSION"))));
    }
    open_document(&state, window.label(), &p)
}

#[tauri::command]
pub fn new_window(app: AppHandle) -> Result<(), String> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(1);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let label = format!("win-{n}");
    tauri::WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::App("index.html".into()))
        .title("MD Viewer Pro")
        .inner_size(1280.0, 900.0)
        .min_inner_size(480.0, 360.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn pick_file(state: State<'_, AppState>) -> Option<String> {
    let p = rfd::FileDialog::new()
        .add_filter("Markdown / Text / YAML", &["md", "markdown", "txt", "yml", "yaml"])
        .add_filter("All Files", &["*"])
        .pick_file()?;
    state.approve(&p);
    Some(p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn pick_save(state: State<'_, AppState>, suggested: String, kind: Option<String>) -> Option<String> {
    // 開いている書類の種別に合わせて、保存ダイアログの先頭フィルタを決める。
    // （.txt 文書なら Text を先頭にし、既定の拡張子が .md に化けないようにする）
    let is_text = matches!(kind.as_deref(), Some("txt"));
    let mut dlg = rfd::FileDialog::new();
    dlg = if is_text {
        dlg.add_filter("Text", &["txt"])
            .add_filter("Markdown", &["md", "markdown"])
            .add_filter("HTML", &["html"])
    } else {
        dlg.add_filter("Markdown", &["md", "markdown"])
            .add_filter("Text", &["txt"])
            .add_filter("HTML", &["html"])
    };
    let p = dlg.set_file_name(&suggested).save_file()?;
    state.approve(&p);
    Some(p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn read_file_text(path: String) -> Result<String, String> {
    let (s, _w) = doc::read_file(Path::new(&path)).map_err(|e| e.to_string())?;
    Ok(s)
}

#[tauri::command]
pub fn render(source: String, hard_breaks: bool) -> Rendered {
    render_markdown(&source, RenderOptions { hard_breaks, allow_raw_html: true })
}

#[tauri::command]
pub fn save_document(
    state: State<'_, AppState>,
    window: WebviewWindow,
    path: Option<String>,
    source: String,
) -> Result<String, String> {
    let target = match path {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => return Err("保存先が指定されていません".into()),
    };
    if !state.is_approved(&target) {
        return Err("保存先が許可されていません（保存ダイアログから選び直してください）".into());
    }
    doc::write_file(&target, &source).map_err(|e| e.to_string())?;
    {
        let mut d = state.doc.lock().unwrap();
        if let Some(doc) = d.get_mut(window.label()) {
            doc.source = source.clone();
            doc.path = Some(target.clone());
            doc.dirty = false;
        }
    }
    if let Some(name) = target.file_name().and_then(|s| s.to_str()) {
        let _ = window.set_title(&format!("{name} — MD Viewer Pro {}", version_label(env!("CARGO_PKG_VERSION"))));
    }
    let mut s = state.settings.lock().unwrap().clone();
    let p = target.to_string_lossy().to_string();
    if let Some(dir) = target.parent() {
        s.last_dir = dir.to_string_lossy().to_string();
    }
    s.recent.retain(|r| r != &p);
    s.recent.insert(0, p.clone());
    s.recent.truncate(12);
    *state.settings.lock().unwrap() = s.clone();
    let _ = settings::save(&s);
    Ok(p)
}

#[tauri::command]
pub fn save_text(state: State<'_, AppState>, path: String, content: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !state.is_approved(&p) {
        return Err("保存先が許可されていません（保存ダイアログから選び直してください）".into());
    }
    doc::write_file(&p, &content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Bootstrap, String> {
    let mut s = settings.validate();
    // recent / last_dir / last_pdf_dir は Rust 側が管理する値。フロントエンドは
    // 起動時の古い値を持っているため、ここで現在値を保護する（上書きで失わない）。
    {
        let guard = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        s.recent.clone_from(&guard.recent);
        s.last_dir.clone_from(&guard.last_dir);
        s.last_pdf_dir.clone_from(&guard.last_pdf_dir);
    }
    // フロントエンドが持つ window 値は起動時のものなので、保存直前に
    // 実際のウィンドウ状態で上書きする（リサイズ後の設定変更で古い値が残らない）。
    capture_window_state(&app, &mut s);
    settings::save(&s).map_err(|e| e.to_string())?;
    *state.settings.lock().unwrap_or_else(|e| e.into_inner()) = s;
    Ok(bootstrap(state))
}

#[tauri::command]
pub fn copy_text(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_external(url: String) -> Result<(), String> {
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")) {
        return Err("許可されていないURLスキームです".into());
    }
    open::that(url).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal_path(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if path.starts_with('-') || !p.exists() || !state.is_approved(&p) {
        return Err("表示できないパスです".into());
    }
    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("open")
            .args(["-R", &path])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Finder で表示できませんでした".into());
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        // explorer.exe /select,"<full path>"
        // Explorer は非ゼロ終了コードを返すことがあるが、起動できていれば成功とみなす
        use std::os::windows::process::CommandExt;
        let full_path = if p.is_absolute() {
            p.clone()
        } else {
            std::env::current_dir()
                .map(|d| d.join(&p))
                .unwrap_or_else(|_| p.clone())
        };
        let _ = std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", full_path.display()))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        open::that(path).map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn clips_get(state: State<'_, AppState>) -> Vec<String> {
    state.clips.lock().unwrap().clone()
}

#[tauri::command]
pub fn clip_add(state: State<'_, AppState>, text: String) -> Vec<String> {
    let normalized: String = text.chars().take(MAX_CLIP_LEN).collect();
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return state.clips.lock().unwrap().clone();
    }
    let mut clips = state.clips.lock().unwrap();
    clips.retain(|c| c != trimmed);
    clips.insert(0, trimmed.to_string());
    clips.truncate(MAX_CLIPS);
    let _ = state::save_clips(&clips);
    clips.clone()
}

#[tauri::command]
pub fn clip_remove(state: State<'_, AppState>, index: usize) -> Vec<String> {
    let mut clips = state.clips.lock().unwrap();
    if index < clips.len() {
        clips.remove(index);
        let _ = state::save_clips(&clips);
    }
    clips.clone()
}

#[tauri::command]
pub fn fonts_list(state: State<'_, AppState>) -> Vec<String> {
    state.fonts.lock().unwrap().clone()
}

#[tauri::command]
pub fn font_add(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("Fonts", &["ttf", "otf", "ttc"])
        .pick_file()
    else {
        return Ok(state.fonts.lock().unwrap().clone());
    };
    std::fs::create_dir_all(state::fonts_dir()).map_err(|e| e.to_string())?;
    let name = path.file_name().ok_or("不正なファイル名")?.to_string_lossy().to_string();
    let dest = state::fonts_dir().join(&name);
    std::fs::copy(&path, &dest).map_err(|e| e.to_string())?;
    let mut fonts = state::load_fonts();
    fonts.push(
        Path::new(&name)
            .file_stem()
            .map(|s| s.to_string_lossy().replace('_', " "))
            .unwrap_or(name),
    );
    fonts.sort();
    fonts.dedup();
    *state.fonts.lock().unwrap() = fonts.clone();
    Ok(fonts)
}

#[tauri::command]
pub fn font_remove(state: State<'_, AppState>, family: String) -> Result<Vec<String>, String> {
    if let Ok(entries) = std::fs::read_dir(state::fonts_dir()) {
        for entry in entries.flatten() {
            let p = entry.path();
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().replace('_', " "))
                .unwrap_or_default();
            if stem == family {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
    let fonts = state::load_fonts();
    *state.fonts.lock().unwrap() = fonts.clone();
    Ok(fonts)
}

fn read_themes() -> Vec<ThemeInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(state::themes_dir()) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let name = v
            .get("name")
            .and_then(|n| n.as_str())
            .map(|s| s.to_string())
            .or_else(|| p.file_stem().map(|s| s.to_string_lossy().to_string()))
            .unwrap_or_default();
        let accent = v
            .get("accent")
            .and_then(|a| a.as_str())
            .map(theme::normalize_accent)
            .unwrap_or_default();
        let dark = v.get("dark").and_then(|d| d.as_bool()).unwrap_or(true);
        out.push(ThemeInfo { name, accent, dark });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[tauri::command]
pub fn themes_list() -> Vec<ThemeInfo> {
    read_themes()
}

#[tauri::command]
pub fn open_themes_dir() -> Result<(), String> {
    let dir = state::themes_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open::that(dir).map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
fn merge_pdfs(parts: Vec<Vec<u8>>) -> Result<Vec<u8>, String> {
    let mut out = lopdf::Document::with_version("1.5");
    let mut page_ids: Vec<lopdf::ObjectId> = Vec::new();
    let mut next: u32 = 1;
    for bytes in parts {
        let mut d = lopdf::Document::load_mem(&bytes).map_err(|e| e.to_string())?;
        d.renumber_objects_with(next);
        next = d.max_id + 1;
        for (_, pid) in d.get_pages() {
            page_ids.push(pid);
        }
        for (id, obj) in d.objects {
            out.objects.insert(id, obj);
        }
    }
    let pages_id = (next, 0u16);
    let kids: Vec<lopdf::Object> = page_ids
        .iter()
        .map(|id| lopdf::Object::Reference(*id))
        .collect();
    let mut pages = lopdf::Dictionary::new();
    pages.set("Type", lopdf::Object::Name(b"Pages".to_vec()));
    pages.set("Kids", lopdf::Object::Array(kids));
    pages.set("Count", page_ids.len() as i64);
    out.objects.insert(pages_id, lopdf::Object::Dictionary(pages));
    for pid in &page_ids {
        if let Ok(dict) = out.get_dictionary_mut(*pid) {
            dict.set("Parent", lopdf::Object::Reference(pages_id));
        }
    }
    let catalog_id = (next + 1, 0u16);
    let mut cat = lopdf::Dictionary::new();
    cat.set("Type", lopdf::Object::Name(b"Catalog".to_vec()));
    cat.set("Pages", lopdf::Object::Reference(pages_id));
    out.objects.insert(catalog_id, lopdf::Object::Dictionary(cat));
    out.trailer.set("Root", lopdf::Object::Reference(catalog_id));
    out.max_id = next + 1;
    let mut buf = Vec::new();
    out.save_to(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

/// 表示中のページを A4 相当の矩形で分割キャプチャし、1 つの PDF に結合する。
/// 余白は WebView2 の PrintSettings に渡すため、macOS では無視される。
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn export_pdf(
    state: State<'_, AppState>,
    window: WebviewWindow,
    path: String,
    page_w: f64,
    page_h: f64,
    pages: u32,
    margin_top: Option<f64>,
    margin_bottom: Option<f64>,
    margin_left: Option<f64>,
    margin_right: Option<f64>,
) -> Result<u64, String> {
    let target = PathBuf::from(&path);
    let selftest = std::env::args().any(|a| a == "--selftest" || a == "--export-pdf");
    if !selftest && !state.is_approved(&target) {
        return Err("保存先が許可されていません".into());
    }
    if pages == 0 || pages > 2000 {
        return Err("ページ数が不正です".into());
    }

    #[cfg(target_os = "macos")]
    {
        use block2::RcBlock;
        use objc2_foundation::{NSData, NSError};
        use objc2_web_kit::{WKPDFConfiguration, WKWebView};

        let mut parts: Vec<Vec<u8>> = Vec::new();
        for i in 0..pages {
            let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<u8>, String>>();
            let y = page_h * i as f64;
            window
                .with_webview(move |wv| {
                    let wk = wv.inner() as *mut WKWebView;
                    if wk.is_null() {
                        let _ = tx.send(Err("no webview".into()));
                        return;
                    }
                    unsafe {
                        let cfg = WKPDFConfiguration::new(objc2::MainThreadMarker::new_unchecked());
                        cfg.setRect(objc2_foundation::NSRect {
                            origin: objc2_foundation::NSPoint { x: 0.0, y },
                            size: objc2_foundation::NSSize { width: page_w, height: page_h },
                        });
                        let tx2 = tx.clone();
                        let handler = RcBlock::new(move |data: *mut NSData, _err: *mut NSError| {
                            let bytes = if data.is_null() { None } else { Some((*data).to_vec()) };
                            let _ = tx2.send(bytes.ok_or_else(|| "empty page".to_string()));
                        });
                        (*wk).createPDFWithConfiguration_completionHandler(Some(&cfg), &handler);
                    }
                })
                .map_err(|e| e.to_string())?;
            let bytes = rx
                .recv_timeout(std::time::Duration::from_secs(30))
                .map_err(|_| format!("ページ {} の生成がタイムアウトしました", i + 1))??;
            parts.push(bytes);
        }
        let merged = merge_pdfs(parts)?;
        std::fs::write(&target, &merged).map_err(|e| e.to_string())?;
        // 直後に cfg(not(macos)) のブロックが続くため return で抜ける。
        #[allow(clippy::needless_return)]
        return Ok(merged.len() as u64);
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::sync::mpsc;
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE,
            COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT, ICoreWebView2_7, ICoreWebView2Environment6,
            ICoreWebView2PrintSettings,
        };
        use webview2_com::PrintToPdfCompletedHandler;
        use windows::core::{Interface, PCWSTR};

        // Resolve absolute path
        let abs_path = if target.is_absolute() {
            target.clone()
        } else {
            std::env::current_dir()
                .map(|d| d.join(&target))
                .unwrap_or_else(|_| target.clone())
        };
        let abs_path_wide: Vec<u16> = abs_path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

        // Default margins 0.79in (~20mm) when not provided
        let mt = margin_top.unwrap_or(0.79);
        let mb = margin_bottom.unwrap_or(0.79);
        let ml = margin_left.unwrap_or(0.79);
        let mr = margin_right.unwrap_or(0.79);

        let (tx, rx) = mpsc::channel::<Result<bool, String>>();

        window
            .with_webview(move |wv| {
                let controller = wv.controller();
                let core_webview2 = unsafe { match controller.CoreWebView2() {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx.send(Err(format!("CoreWebView2 取得失敗: {}", e)));
                        return;
                    }
                }};

                // Cast to ICoreWebView2_7 first (has Environment via deref to ICoreWebView2_2)
                let webview2_7: ICoreWebView2_7 = match core_webview2.cast() {
                    Ok(w) => w,
                    Err(e) => {
                        let _ = tx.send(Err(format!("ICoreWebView2_7 キャスト失敗: {}", e)));
                        return;
                    }
                };

                // Get environment from CoreWebView2_7 to create print settings
                let environment = unsafe { match webview2_7.Environment() {
                    Ok(env) => env,
                    Err(e) => {
                        let _ = tx.send(Err(format!("Environment 取得失敗: {}", e)));
                        return;
                    }
                }};

                // Cast to ICoreWebView2Environment6 for CreatePrintSettings
                let env6: ICoreWebView2Environment6 = match environment.cast() {
                    Ok(e) => e,
                    Err(e) => {
                        let _ = tx.send(Err(format!("ICoreWebView2Environment6 キャスト失敗: {}", e)));
                        return;
                    }
                };

                // Create print settings
                let print_settings: ICoreWebView2PrintSettings = unsafe { match env6.CreatePrintSettings() {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = tx.send(Err(format!("CreatePrintSettings 失敗: {}", e)));
                        return;
                    }
                }};

                // Configure print settings
                // Orientation: 0 = portrait, 1 = landscape (COREWEBVIEW2_PRINT_ORIENTATION)
                let orientation = if page_w > page_h {
                    COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE
                } else {
                    COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT
                };
                // Convert px (96 DPI) to inches
                let page_width_in = page_w / 96.0;
                let page_height_in = page_h / 96.0;

                unsafe {
                    if let Err(e) = print_settings.SetOrientation(orientation) {
                        let _ = tx.send(Err(format!("SetOrientation 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetPageWidth(page_width_in) {
                        let _ = tx.send(Err(format!("SetPageWidth 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetPageHeight(page_height_in) {
                        let _ = tx.send(Err(format!("SetPageHeight 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetMarginTop(mt) {
                        let _ = tx.send(Err(format!("SetMarginTop 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetMarginBottom(mb) {
                        let _ = tx.send(Err(format!("SetMarginBottom 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetMarginLeft(ml) {
                        let _ = tx.send(Err(format!("SetMarginLeft 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetMarginRight(mr) {
                        let _ = tx.send(Err(format!("SetMarginRight 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetShouldPrintBackgrounds(true) {
                        let _ = tx.send(Err(format!("SetShouldPrintBackgrounds 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetShouldPrintHeaderAndFooter(false) {
                        let _ = tx.send(Err(format!("SetShouldPrintHeaderAndFooter 失敗: {}", e)));
                        return;
                    }
                    if let Err(e) = print_settings.SetScaleFactor(1.0) {
                        let _ = tx.send(Err(format!("SetScaleFactor 失敗: {}", e)));
                        return;
                    }
                }

                // Create completion handler using the macro-generated create method
                // Signature: FnOnce(Result<(), windows::core::Error>, bool) -> Result<(), windows::core::Error>
                let tx_clone = tx.clone();
                let handler = PrintToPdfCompletedHandler::create(Box::new(move |hr_result: Result<(), windows::core::Error>, success: bool| {
                    if hr_result.is_ok() && success {
                        let _ = tx_clone.send(Ok(true));
                    } else {
                        let err_msg = match hr_result {
                            Err(e) => format!("PrintToPdf 失敗: HRESULT={:08X}", e.code().0),
                            Ok(_) => "PrintToPdf 失敗: unknown error".to_string(),
                        };
                        let _ = tx_clone.send(Err(err_msg));
                    }
                    Ok(())
                }));

                // Call PrintToPdf with wide string path
                let path_pcwstr = PCWSTR(abs_path_wide.as_ptr());
                unsafe {
                    if let Err(e) = webview2_7.PrintToPdf(path_pcwstr, &print_settings, &handler) {
                        let _ = tx.send(Err(format!("PrintToPdf 呼び出し失敗: {}", e)));
                    }
                }
            })
            .map_err(|e| e.to_string())?;

        // Wait for completion (async command, so we can await)
        let _result = rx
            .recv_timeout(std::time::Duration::from_secs(60))
            .map_err(|_| "PrintToPdf がタイムアウトしました".to_string())??;

        // Return file size
        let metadata = std::fs::metadata(&abs_path).map_err(|e| e.to_string())?;
        Ok(metadata.len())
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let _ = (&state, &window, page_w, page_h, &margin_top, &margin_bottom, &margin_left, &margin_right);
        Err("このプラットフォームでは未対応です".into())
    }
}

#[tauri::command]
pub fn print_page(window: WebviewWindow) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        window.print().map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        window.eval("window.print()").map_err(|e| e.to_string())
    }
}

#[derive(Serialize)]
pub struct PaletteReply {
    pub palette: Palette,
    pub accent: String,
    pub heading: String,
    pub dark: bool,
}

/// 設定を保存せずにテーマ配色だけを返す（スクリーンショット検証用）。
#[tauri::command]
pub fn palette_for_theme(theme: String, accent: String) -> PaletteReply {
    let s = Settings { theme, accent_color: accent, ..Default::default() };
    let (palette, accent, heading, dark) = build_palette(&s);
    PaletteReply { palette, accent, heading, dark }
}

/// 実 WKWebView をオフスクリーンで描画し PNG に保存する（UI 検証用）。
#[tauri::command]
pub fn take_screenshot(app: AppHandle, output: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use block2::RcBlock;
        use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
        use objc2_foundation::{NSDictionary, NSError};
        use objc2_web_kit::{WKSnapshotConfiguration, WKWebView};

        let Some(window) = app.get_webview_window("main") else {
            return Err("window not found".into());
        };
        let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<u8>, String>>();
        let out2 = output.clone();
        window
            .with_webview(move |wv| {
                let wk = wv.inner() as *mut WKWebView;
                if wk.is_null() {
                    let _ = tx.send(Err("no webview".into()));
                    return;
                }
                unsafe {
                    let cfg = WKSnapshotConfiguration::new(objc2::MainThreadMarker::new_unchecked());
                    let tx2 = tx.clone();
                    let handler = RcBlock::new(move |image: *mut NSImage, _err: *mut NSError| {
                        if image.is_null() {
                            let _ = tx2.send(Err("snapshot returned nil".into()));
                            return;
                        }
                        let bytes = (|| -> Option<Vec<u8>> {
                            let tiff = (*image).TIFFRepresentation()?;
                            let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
                            let props = NSDictionary::new();
                            let png = rep.representationUsingType_properties(
                                NSBitmapImageFileType::PNG,
                                &props,
                            )?;
                            Some(png.to_vec())
                        })();
                        let _ = tx2.send(bytes.ok_or_else(|| "png encode failed".to_string()));
                    });
                    (*wk).takeSnapshotWithConfiguration_completionHandler(Some(&cfg), &handler);
                }
                let _ = out2;
            })
            .map_err(|e| e.to_string())?;
        let bytes = rx
            .recv_timeout(std::time::Duration::from_secs(20))
            .map_err(|_| "snapshot timeout".to_string())??;
        std::fs::write(&output, bytes).map_err(|e| e.to_string())?;
        // 直後に cfg(not(macos)) のブロックが続くため return で抜ける。
        #[allow(clippy::needless_return)]
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (&app, &output);
        Err("unsupported platform".into())
    }
}

#[tauri::command]
pub fn system_theme_dark() -> bool {
    dark_now()
}

/// Windows の「既定のアプリ」設定画面を開く。
/// `ms-settings:defaultapps?registeredAppUser=MDViewerPro` を試し、
/// 失敗したら `ms-settings:defaultapps` にフォールバックする。
#[tauri::command]
pub fn open_default_apps_settings() -> Result<(), String> {
    // 最初にアプリ固有の URI スキームを試す
    if open::that("ms-settings:defaultapps?registeredAppUser=MDViewerPro").is_ok() {
        return Ok(());
    }
    // フォールバック: 汎用の既定のアプリ設定
    open::that("ms-settings:defaultapps").map_err(|e| e.to_string())
}

#[tauri::command]
pub fn app_paths() -> Paths {
    Paths {
        config: state::app_dir().to_string_lossy().to_string(),
        themes: state::themes_dir().to_string_lossy().to_string(),
        fonts: state::fonts_dir().to_string_lossy().to_string(),
        clips: state::clips_path().to_string_lossy().to_string(),
    }
}

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub fn mark_start() {
    let _ = START.set(std::time::Instant::now());
}

#[tauri::command]
/// セルフテスト専用: メインウィンドウの大きさを論理ピクセルで変える。
/// ACL を広げずに、ツールバー高さの実測（要求 3）を行うための内部コマンド。
pub fn selftest_resize(window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    if !std::env::args().any(|a| a == "--selftest") {
        return Err("selftest only".into());
    }
    // 異常値・巨大サイズでウィンドウを壊さないよう範囲を絞る。
    let w = width.clamp(320.0, 4000.0);
    let h = height.clamp(240.0, 3000.0);
    window
        .set_size(tauri::LogicalSize::new(w, h))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ui_ready(app: AppHandle, state: State<'_, AppState>) -> u128 {
    let ms = START.get().map(|t| t.elapsed().as_millis()).unwrap_or(0);
    let path = state::app_dir().join("startup.json");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, format!("{{\"version\":\"{}\",\"ready_ms\":{}}}", env!("CARGO_PKG_VERSION"), ms));

    // フロントエンドの購読が終わったので、起動直後に届いて取りこぼしたパスを流す。
    // （macOS の openURLs は WebView 準備前に来るため、ここで合流させる）
    state.ui_ready.store(true, std::sync::atomic::Ordering::SeqCst);
    let pending = state.take_pending_paths();
    if !pending.is_empty() {
        use tauri::Emitter;
        let handle = app.clone();
        // 購読直後の JS がイベントを処理できるよう、1 フレーム待ってから発行する。
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            for p in pending {
                let _ = handle.emit("open-path", p);
            }
        });
    }
    ms
}

#[tauri::command]
pub fn selftest_report(app: AppHandle, payload: serde_json::Value) -> Result<(), String> {
    let path = state::app_dir().join("selftest.json");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        handle.exit(0);
    });
    Ok(())
}

pub fn persist_window_state(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("main").is_none() {
        return Ok(());
    }
    let st = app.state::<AppState>();
    let mut s = {
        let guard = st.settings.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    capture_window_state(app, &mut s);
    let _ = settings::save(&s);
    *st.settings.lock().unwrap_or_else(|e| e.into_inner()) = s;
    Ok(())
}

/// テスト・スクリーンショット用の起動か。このときはウィンドウ状態を
/// 実設定へ書かない（テスト用の寸法で利用者の settings.json を壊さない）。
pub fn test_mode() -> bool {
    std::env::args().any(|a| a == "--selftest" || a == "--screenshot" || a == "--export-pdf")
}

/// 現在のメインウィンドウの状態を設定へ取り込む。
///
/// - 最大化・フルスクリーン中はサイズ・位置を上書きしない。最大化した状態の
///   `inner_size` を通常サイズとして保存してしまうと、最大化を解除したときに
///   巨大なウィンドウになってしまうため。
/// - テストモード（--selftest / --screenshot / --export-pdf）では取り込まない。
pub fn capture_window_state(app: &AppHandle, s: &mut Settings) {
    if test_mode() {
        return;
    }
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let maximized = window.is_maximized().unwrap_or(false);
    let fullscreen = window.is_fullscreen().unwrap_or(false);
    if !maximized && !fullscreen {
        if let Ok(size) = window.inner_size() {
            if size.width > 0 && size.height > 0 {
                s.window.width = size.width as f64;
                s.window.height = size.height as f64;
            }
        }
        if let Ok(pos) = window.outer_position() {
            s.window.x = Some(pos.x as f64);
            s.window.y = Some(pos.y as f64);
        }
    }
    s.window.maximized = maximized;
}

/// 保存済みのウィンドウ状態を起動時に適用する。
///
/// - サイズ・位置は保存時と同じ物理ピクセルで指定する（`persist` と対称）。
/// - 位置は接続中のモニタの内側にあるときだけ復元する（画面外に消えない）。
/// - 失敗しても起動は止めない。
pub fn apply_window_state(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let s = {
        let st = app.state::<AppState>();
        let guard = st.settings.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    };
    let (w, h) = (s.window.width, s.window.height);
    if w.is_finite() && h.is_finite() && w >= 320.0 && h >= 240.0 {
        let _ = window.set_size(tauri::PhysicalSize::new(
            w.round().clamp(320.0, 10_000.0) as u32,
            h.round().clamp(240.0, 10_000.0) as u32,
        ));
    }
    if let (Some(x), Some(y)) = (s.window.x, s.window.y) {
        if x.is_finite() && y.is_finite() && position_is_on_screen(app, x, y) {
            let _ = window.set_position(tauri::PhysicalPosition::new(
                x.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32,
                y.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32,
            ));
        }
    }
    if s.window.maximized {
        let _ = window.maximize();
    }
}

/// ウィンドウ左上がモニタ内（タイトルバーを掴める位置）にあるか。
fn rect_contains_point(rect: (f64, f64, f64, f64), x: f64, y: f64) -> bool {
    let (mx, my, mw, mh) = rect;
    // 端に 8px の遊び、右下は 40px 以上内側（タイトルバーが画面外に出ない）。
    x >= mx - 8.0 && y >= my - 8.0 && x < mx + mw - 40.0 && y < my + mh - 40.0
}

fn position_is_on_screen(app: &AppHandle, x: f64, y: f64) -> bool {
    let Ok(monitors) = app.available_monitors() else {
        return false;
    };
    monitors.iter().any(|m| {
        let p = m.position();
        let s = m.size();
        rect_contains_point(
            (p.x as f64, p.y as f64, s.width as f64, s.height as f64),
            x,
            y,
        )
    })
}

/// リサイズ・移動中の保存を間引く（ディスク書き込みを増やしすぎない）。
pub fn persist_window_state_throttled(app: &AppHandle, min_interval: std::time::Duration) {
    use std::sync::Mutex;
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let now = std::time::Instant::now();
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = *last {
            if now.duration_since(t) < min_interval {
                return;
            }
        }
        *last = Some(now);
    }
    let _ = persist_window_state(app);
}

#[cfg(test)]
mod window_tests {
    use super::rect_contains_point;

    #[test]
    fn point_inside_primary_monitor() {
        let m = (0.0, 0.0, 1920.0, 1080.0);
        assert!(rect_contains_point(m, 100.0, 80.0));
        assert!(rect_contains_point(m, 0.0, 0.0));
        // 右下の 40px はタイトルバー保護のため不可。
        assert!(!rect_contains_point(m, 1900.0, 80.0));
        assert!(!rect_contains_point(m, 100.0, 1060.0));
    }

    #[test]
    fn point_inside_secondary_monitor_with_negative_origin() {
        let m = (-1920.0, 0.0, 1920.0, 1080.0);
        assert!(rect_contains_point(m, -1800.0, 100.0));
        assert!(!rect_contains_point(m, 10.0, 100.0));
    }
}

#[cfg(test)]
mod startup_tests {
    use super::*;
    use std::fs;

    #[test]
    fn startup_paths_filters_flags_and_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let f1 = tmp.path().join("a.md");
        let f2 = tmp.path().join("b.md");
        fs::write(&f1, "a").unwrap();
        fs::write(&f2, "b").unwrap();

        let args = vec![
            "app".into(),
            "--screenshot".into(),
            "out.png".into(),
            f1.to_string_lossy().to_string(),
            "--export-pdf".into(),
            "in.md".into(),
            "out.pdf".into(),
            f2.to_string_lossy().to_string(),
            f1.to_string_lossy().to_string(), // 重複
            "--flag=value".into(),
            "not_a_file.txt".into(),
        ];
        let paths = startup_paths_from(&args);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0], f1);
        assert_eq!(paths[1], f2);
    }

    #[test]
    fn startup_paths_ignores_missing_files() {
        let tmp = tempfile::tempdir().unwrap();
        let f1 = tmp.path().join("exists.md");
        fs::write(&f1, "x").unwrap();
        let missing = tmp.path().join("missing.md");

        let args = vec![
            "app".into(),
            f1.to_string_lossy().to_string(),
            missing.to_string_lossy().to_string(),
        ];
        let paths = startup_paths_from(&args);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], f1);
    }

    #[test]
    fn startup_paths_handles_flag_equals_form() {
        let tmp = tempfile::tempdir().unwrap();
        let f1 = tmp.path().join("a.md");
        fs::write(&f1, "a").unwrap();

        let args = vec![
            "app".into(),
            "--theme=dark".into(),
            f1.to_string_lossy().to_string(),
        ];
        let paths = startup_paths_from(&args);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], f1);
    }
}
