//! 設定の永続化。
//!
//! - 旧アプリ `~/.mdviewer/settings.json` のキーを読める（未知キーは無視）。
//! - 保存は同一ディレクトリの一時ファイル + rename（原子的）。
//! - 破損時は既定値で起動し、壊れたファイルは `.bak` として退避する。

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::theme::normalize_accent;

pub const SETTINGS_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WindowState {
    pub width: f64,
    pub height: f64,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        WindowState { width: 1280.0, height: 900.0, x: None, y: None, maximized: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub lang: String,
    /// "dark" / "light" / "system" / プラグインテーマ名
    pub theme: String,
    pub accent_color: String,
    pub font_family: String,
    pub font_size: u32,
    pub scale_idx: usize,
    pub page_mode: String,
    pub margins: [u32; 4],
    pub hard_breaks: bool,
    pub show_toc: bool,
    pub show_clip: bool,
    pub follow_scroll: bool,
    pub bold_mode: bool,
    pub recent: Vec<String>,
    pub last_dir: String,
    pub last_pdf_dir: String,
    pub pdf_embed_images: bool,
    /// "portrait" / "landscape"
    pub pdf_orientation: String,
    pub pdf_margins: [u32; 4],
    /// "" = follow app theme, otherwise theme name
    pub pdf_theme: String,
    /// A4 プレビューのユーザーズーム倍率（1.0 = フィット基準）。
    /// 自動フィット係数に掛ける。0.25〜4.0 にクランプする。
    pub preview_zoom: f64,
    pub window: WindowState,
    /// 旧アプリの `window_geometry`（"wxh+x+y"）を保持しておく（移行用）。
    pub window_geometry: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: SETTINGS_VERSION,
            lang: "ja".into(),
            theme: "dark".into(),
            accent_color: String::new(),
            font_family: default_font_family(),
            font_size: 16,
            scale_idx: 2,
            page_mode: "free".into(),
            margins: [20, 20, 20, 20],
            hard_breaks: true,
            show_toc: true,
            show_clip: false,
            follow_scroll: true,
            bold_mode: false,
            recent: Vec::new(),
            last_dir: String::new(),
            last_pdf_dir: String::new(),
            pdf_embed_images: true,
            pdf_orientation: "portrait".into(),
            pdf_margins: [20, 20, 20, 20],
            pdf_theme: String::new(),
            preview_zoom: 1.0,
            window: WindowState::default(),
            window_geometry: String::new(),
        }
    }
}

/// プラットフォーム別の既定フォント。
#[cfg(target_os = "windows")]
fn default_font_family() -> String {
    "Yu Gothic UI".into()
}

#[cfg(not(target_os = "windows"))]
fn default_font_family() -> String {
    "Helvetica Neue".into()
}

/// A4 プレビューのズーム倍率の範囲。UI（app.js）と同じ値にする。
pub const PREVIEW_ZOOM_MIN: f64 = 0.25;
pub const PREVIEW_ZOOM_MAX: f64 = 4.0;

/// 有限値だけを受け付け、範囲外・NaN・無限大は安全な値へ丸める。
pub fn sanitize_preview_zoom(v: f64) -> f64 {
    if !v.is_finite() {
        return 1.0;
    }
    v.clamp(PREVIEW_ZOOM_MIN, PREVIEW_ZOOM_MAX)
}

impl Settings {
    pub fn validate(mut self) -> Self {
        self.theme = self.theme.trim().to_lowercase();
        if self.theme.is_empty() {
            self.theme = "dark".into();
        }
        if !matches!(self.lang.as_str(), "ja" | "en" | "de" | "fr" | "zh") {
            self.lang = "ja".into();
        }
        if self.scale_idx > 4 {
            self.scale_idx = 2;
        }
        if !matches!(self.pdf_orientation.as_str(), "portrait" | "landscape") {
            self.pdf_orientation = "portrait".into();
        }
        for m in &mut self.pdf_margins {
            *m = (*m).min(60);
        }
        if !matches!(self.page_mode.as_str(), "free" | "a4") {
            self.page_mode = "free".into();
        }
        self.accent_color = normalize_accent(&self.accent_color);
        self.font_size = self.font_size.clamp(10, 40);
        for m in &mut self.margins {
            *m = (*m).min(80);
        }
        self.preview_zoom = sanitize_preview_zoom(self.preview_zoom);
        // ウィンドウ状態: 有限値のみ受け付ける（壊れた JSON で巨大ウィンドウを作らない）。
        if !self.window.width.is_finite() || self.window.width < 1.0 {
            self.window.width = WindowState::default().width;
        }
        if !self.window.height.is_finite() || self.window.height < 1.0 {
            self.window.height = WindowState::default().height;
        }
        self.window.width = self.window.width.clamp(320.0, 10_000.0);
        self.window.height = self.window.height.clamp(240.0, 10_000.0);
        if self.window.x.is_some_and(|v| !v.is_finite()) {
            self.window.x = None;
        }
        if self.window.y.is_some_and(|v| !v.is_finite()) {
            self.window.y = None;
        }
        if self.recent.len() > 12 {
            self.recent.truncate(12);
        }
        self.version = SETTINGS_VERSION;
        self
    }

    pub fn scale(&self) -> f64 {
        const STEPS: [f64; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];
        STEPS[self.scale_idx.min(4)]
    }
}

/// 設定ディレクトリ。
/// Windows: `%APPDATA%\MDViewerPro`
/// 非Windows: `~/.mdviewer`（旧アプリとの互換のため）
pub fn settings_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("MDViewerPro");
        }
        // フォールバック: ホームディレクトリ
        dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".mdviewer")
    }
    #[cfg(not(target_os = "windows"))]
    {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".mdviewer")
    }
}

/// 旧設定ディレクトリ（`~/.mdviewer`）。
/// Windows で新ディレクトリが存在せず、旧ディレクトリが存在する場合に移行対象となる。
#[cfg(target_os = "windows")]
fn legacy_settings_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".mdviewer")
}

/// Windows での設定移行を一度だけ行う。
/// 新ディレクトリが存在せず、旧ディレクトリが存在する場合、
/// 設定ファイル・クリップボード・テーマ・フォントを再帰的にコピーする。
/// 失敗しても既定値で起動できるようエラーは握り潰す。旧ディレクトリは削除しない。
#[cfg(target_os = "windows")]
fn migrate_legacy_settings_once() {
    use std::fs;

    let new_dir = settings_dir();
    let legacy_dir = legacy_settings_dir();

    // 新ディレクトリが既に存在する場合は移行不要
    if new_dir.exists() {
        return;
    }
    // 旧ディレクトリが存在しない場合も移行不要
    if !legacy_dir.exists() {
        return;
    }

    // 移行対象のファイル/ディレクトリ
    const MIGRATE_TARGETS: &[&str] = &[
        "settings.json",
        "clipboard.json",
        "themes",
        "fonts",
    ];

    // 新ディレクトリを作成
    let _ = fs::create_dir_all(&new_dir);

    for target in MIGRATE_TARGETS {
        let src = legacy_dir.join(target);
        let dst = new_dir.join(target);
        if !src.exists() {
            continue;
        }
        if src.is_dir() {
            // ディレクトリの場合は再帰コピー
            let _ = copy_dir_recursive(&src, &dst);
        } else {
            // ファイルの場合は単純コピー
            let _ = fs::copy(&src, &dst);
        }
    }
}

/// 再帰的にディレクトリをコピーするヘルパー。
/// エラーは無視する（呼び出し側で握り潰す）。
#[cfg(target_os = "windows")]
fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::fs;
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn settings_path() -> PathBuf {
    settings_dir().join("settings.json")
}

/// 公開用の設定読み込み。Windows では初回起動時に移行を試みる。
pub fn load() -> Settings {
    #[cfg(target_os = "windows")]
    {
        migrate_legacy_settings_once();
    }
    load_from(&settings_path())
}

/// 読み込み（パス指定版）。壊れていれば既定値 + 退避。
pub fn load_from(path: &Path) -> Settings {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Settings>(&text) {
            Ok(s) => s.validate(),
            Err(_) => {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let _ = fs::rename(path, path.with_extension(format!("json.bak-{stamp}")));
                Settings::default()
            }
        },
        Err(_) => Settings::default(),
    }
}

/// 原子的保存（tmp → fsync → rename）。
pub fn save_to(path: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(s)?;
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn save(s: &Settings) -> std::io::Result<()> {
    save_to(&settings_path(), s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn defaults_validate() {
        let s = Settings::default().validate();
        assert_eq!(s.lang, "ja");
        assert_eq!(s.scale(), 1.0);
        assert!(s.hard_breaks);
    }

    #[test]
    fn invalid_values_are_repaired() {
        let s = Settings { lang: "xx".into(), page_mode: "letter".into(), scale_idx: 9, ..Default::default() }
            .validate();
        assert_eq!(s.lang, "ja");
        assert_eq!(s.page_mode, "free");
        assert_eq!(s.scale_idx, 2);
    }

    #[test]
    fn legacy_json_is_accepted_and_unknown_keys_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("settings.json");
        fs::write(
            &p,
            r##"{"lang":"en","theme":"light","font_family":"Hiragino Sans","accent_color":"#AABBCC",
                "show_toc":false,"hard_breaks":false,"window_geometry":"1280x900+10+20","unknown_key":1}"##,
        )
        .unwrap();
        let s = load_from(&p);
        assert_eq!(s.lang, "en");
        assert_eq!(s.theme, "light");
        assert_eq!(s.accent_color, "#aabbcc");
        assert!(!s.show_toc);
        assert_eq!(s.window_geometry, "1280x900+10+20");
    }

    #[test]
    fn corrupted_file_falls_back_and_is_backed_up() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("settings.json");
        fs::write(&p, "{not json").unwrap();
        let s = load_from(&p);
        assert_eq!(s.lang, "ja");
        let backups: Vec<_> = std::fs::read_dir(tmp.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("settings.json.bak-"))
            .collect();
        assert_eq!(backups.len(), 1);
    }

    #[test]
    fn atomic_save_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("settings.json");
        let s = Settings { lang: "fr".into(), recent: vec!["/a.md".into()], ..Default::default() };
        save_to(&p, &s).unwrap();
        let mut got = String::new();
        fs::File::open(&p).unwrap().read_to_string(&mut got).unwrap();
        let back: Settings = serde_json::from_str(&got).unwrap();
        assert_eq!(back.lang, "fr");
        assert_eq!(back.recent, vec!["/a.md".to_string()]);
        assert!(!p.with_extension("json.tmp").exists());
    }

    #[test]
    fn preview_zoom_is_clamped_and_nan_safe() {
        assert_eq!(sanitize_preview_zoom(1.0), 1.0);
        assert_eq!(sanitize_preview_zoom(0.0), PREVIEW_ZOOM_MIN);
        assert_eq!(sanitize_preview_zoom(99.0), PREVIEW_ZOOM_MAX);
        assert_eq!(sanitize_preview_zoom(f64::NAN), 1.0);
        assert_eq!(sanitize_preview_zoom(f64::INFINITY), 1.0);
        let s = Settings {
            preview_zoom: 0.01,
            ..Default::default()
        }
        .validate();
        assert_eq!(s.preview_zoom, PREVIEW_ZOOM_MIN);
    }

    #[test]
    fn broken_window_values_are_repaired() {
        let s = Settings {
            window: WindowState {
                width: f64::NAN,
                height: -5.0,
                x: Some(f64::INFINITY),
                y: Some(12.0),
                maximized: true,
            },
            ..Default::default()
        }
        .validate();
        assert!(s.window.width.is_finite() && s.window.width >= 320.0);
        assert!(s.window.height.is_finite() && s.window.height >= 240.0);
        assert_eq!(s.window.x, None);
        assert_eq!(s.window.y, Some(12.0));
        assert!(s.window.maximized);
    }

    #[test]
    fn user_visible_settings_survive_reload() {
        // 要求 5: 余白・フォント・サイズ・太字・スケール・ズームが
        // 保存 → 読み直しで失われないこと。
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("settings.json");
        let s = Settings {
            font_family: "Hiragino Sans".into(),
            font_size: 21,
            bold_mode: true,
            scale_idx: 3,
            margins: [11, 12, 13, 14],
            page_mode: "a4".into(),
            preview_zoom: 1.75,
            window: WindowState {
                width: 1440.0,
                height: 960.0,
                x: Some(100.0),
                y: Some(80.0),
                maximized: true,
            },
            ..Default::default()
        };
        save_to(&p, &s).unwrap();
        let back = load_from(&p);
        assert_eq!(back.font_family, "Hiragino Sans");
        assert_eq!(back.font_size, 21);
        assert!(back.bold_mode);
        assert_eq!(back.scale_idx, 3);
        assert_eq!(back.margins, [11, 12, 13, 14]);
        assert_eq!(back.page_mode, "a4");
        assert_eq!(back.preview_zoom, 1.75);
        assert_eq!(back.window.width, 1440.0);
        assert_eq!(back.window.height, 960.0);
        assert_eq!(back.window.x, Some(100.0));
        assert_eq!(back.window.y, Some(80.0));
        assert!(back.window.maximized);
    }

    #[test]
    fn old_json_without_preview_zoom_uses_default() {
        // β4.0 以前の settings.json をそのまま読めること（後方互換）。
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("settings.json");
        fs::write(&p, r#"{"lang":"en","font_size":18,"margins":[5,5,5,5]}"#).unwrap();
        let s = load_from(&p);
        assert_eq!(s.lang, "en");
        assert_eq!(s.font_size, 18);
        assert_eq!(s.margins, [5, 5, 5, 5]);
        assert_eq!(s.preview_zoom, 1.0);
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn migrate_legacy_settings_recursive_copy() {
        // 移行ヘルパーの動作確認：旧ディレクトリから新ディレクトリへ再帰コピー。
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join("legacy");
        let new = tmp.path().join("new");
        fs::create_dir_all(legacy.join("themes")).unwrap();
        fs::create_dir_all(legacy.join("fonts")).unwrap();
        fs::write(legacy.join("settings.json"), r#"{"lang":"en"}"#).unwrap();
        fs::write(legacy.join("clipboard.json"), r#"["a","b"]"#).unwrap();
        fs::write(legacy.join("themes").join("custom.json"), r#"{"name":"custom"}"#).unwrap();
        fs::write(legacy.join("fonts").join("Custom_Font.ttf"), b"fake font").unwrap();

        // copy_dir_recursive を直接テスト
        copy_dir_recursive(&legacy, &new).unwrap();

        assert!(new.join("settings.json").exists());
        assert!(new.join("clipboard.json").exists());
        assert!(new.join("themes").join("custom.json").exists());
        assert!(new.join("fonts").join("Custom_Font.ttf").exists());

        // 内容確認
        let s: Settings = serde_json::from_str(&fs::read_to_string(new.join("settings.json")).unwrap()).unwrap();
        assert_eq!(s.lang, "en");
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn windows_default_font_is_yu_gothic_ui() {
        let s = Settings::default();
        assert_eq!(s.font_family, "Yu Gothic UI");
    }
}
