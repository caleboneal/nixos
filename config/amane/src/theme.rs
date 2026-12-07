use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use amane::{Color, Palette as ImagePalette, Service};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_active: Color,
    pub field: Color,
    pub border: Color,
    pub border_focus: Color,
    pub fg: Color,
    pub fg_muted: Color,
    pub on_accent: Color,
    pub accent: Color,
    pub accent_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub bar_bg: Color,
    pub bar_border: Color,
    pub bar_fg: Color,
    pub bar_fg_muted: Color,
    pub bar_pill_active: Color,
    pub workspace_active: Color,
    pub workspace_inactive: Color,
    pub workspace_urgent: Color,
    pub scrim: Color,
    pub lock_card: Color,
    pub shadow: Color,
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub appearance: Appearance,
    /// Filename inside `~/.local/share/wallpapers/`, `~/...`, or an absolute path.
    pub wallpaper: String,
    pub colors: Palette,
    /// True when colors were generated automatically from an image.
    pub generated: bool,
}

#[derive(Debug, Clone)]
struct ExtractedImage {
    colors: Vec<Color>,
    detected: Appearance,
}

impl ExtractedImage {
    fn from_path(path: &Path) -> Option<Self> {
        let path_str = path.to_str()?;
        let mut extracted = ImagePalette::default();
        extracted.open(path_str, 16);
        let colors = extracted.colors().to_vec();
        if colors.is_empty() {
            return None;
        }
        let detected = detect_appearance(&colors);
        Some(Self { colors, detected })
    }

    fn build_palette(&self, appearance: Appearance) -> Palette {
        synthesize_palette(&self.colors, appearance)
    }
}

#[derive(Debug, Clone)]
struct CachedWallpaper {
    path: PathBuf,
    modified: Option<SystemTime>,
    extracted: ExtractedImage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SavedState {
    target: String,
    appearance: Option<Appearance>,
}

const CUSTOM_PREFIX: &str = "image:";

impl Theme {
    pub fn wallpaper_path(&self) -> String {
        resolve_wallpaper(&self.wallpaper)
    }

    pub fn current() -> Theme {
        let state = ThemeService::read();
        state.current().clone()
    }

    pub fn all() -> Vec<Theme> {
        ThemeService::read().themes.clone()
    }

    pub fn select_by_id(id: &str) -> Result<Theme, String> {
        Self::select_by_id_with_appearance(id, None)
    }

    pub fn select_by_id_with_appearance(
        id: &str,
        appearance: Option<Appearance>,
    ) -> Result<Theme, String> {
        let needle = id.trim();
        let (theme, saved) = {
            let mut state = ThemeService::write();
            let Some(index) = state.themes.iter().position(|theme| {
                theme.id.eq_ignore_ascii_case(needle) || theme.name.eq_ignore_ascii_case(needle)
            }) else {
                let names: Vec<&str> = state.themes.iter().map(|t| t.id.as_str()).collect();
                return Err(format!(
                    "unknown theme '{needle}'. available: {} (or pass an image path)",
                    names.join(", ")
                ));
            };

            state.index = index;
            if let Some(mode) = appearance {
                state.apply_appearance_to_current(mode);
            }
            let theme = state.current().clone();
            let saved = state.saved_state();
            (theme, saved)
        };

        save_state(&saved);
        Ok(theme)
    }

    pub fn select_image(path_spec: &str, appearance: Option<Appearance>) -> Result<Theme, String> {
        let resolved = PathBuf::from(resolve_wallpaper(path_spec.trim()));
        if !resolved.is_file() {
            return Err(format!("image not found: {}", resolved.display()));
        }

        let extracted = ExtractedImage::from_path(&resolved)
            .ok_or_else(|| format!("could not decode image (PNG/JPEG/SVG): {}", resolved.display()))?;

        let (theme, saved) = {
            let mut state = ThemeService::write();
            let modified = file_modified(&resolved);

            // If this image is already in the discovered list, just select it.
            if let Some(idx) = state
                .themes
                .iter()
                .position(|t| Path::new(&t.wallpaper_path()) == resolved.as_path())
            {
                state.index = idx;
                if let Some(mode) = appearance {
                    state.apply_appearance_to_current(mode);
                }
            } else {
                let path_string = resolved.to_string_lossy().into_owned();
                let id = format!("{CUSTOM_PREFIX}{path_string}");
                let mode = appearance.unwrap_or(extracted.detected);
                let theme = Theme {
                    id: id.clone(),
                    name: display_name_from_path(&resolved),
                    appearance: mode,
                    wallpaper: path_string,
                    colors: extracted.build_palette(mode),
                    generated: true,
                };
                state.custom = Some(CachedWallpaper {
                    path: resolved,
                    modified,
                    extracted,
                });
                if let Some(override_mode) = appearance {
                    state.appearance_overrides.insert(id.clone(), override_mode);
                } else {
                    state.appearance_overrides.remove(&id);
                }

                // Replace any previous custom entry at the top of the list.
                if let Some(existing) = state.themes.iter().position(|t| t.id.starts_with(CUSTOM_PREFIX)) {
                    state.themes[existing] = theme;
                    state.index = existing;
                } else {
                    state.themes.insert(0, theme);
                    state.index = 0;
                }
            }

            let theme = state.current().clone();
            let saved = state.saved_state();
            (theme, saved)
        };

        save_state(&saved);
        Ok(theme)
    }

    pub fn toggle_appearance() -> Theme {
        let (theme, saved) = {
            let mut state = ThemeService::write();
            let next_mode = state.current().appearance.toggle();
            state.apply_appearance_to_current(next_mode);
            let theme = state.current().clone();
            let saved = state.saved_state();
            (theme, saved)
        };
        save_state(&saved);
        theme
    }

    pub fn next() -> Theme {
        let (theme, saved) = {
            let mut state = ThemeService::write();
            if !state.themes.is_empty() {
                state.index = (state.index + 1) % state.themes.len();
            }
            let theme = state.current().clone();
            let saved = state.saved_state();
            (theme, saved)
        };
        save_state(&saved);
        theme
    }
}

pub struct ThemeService {
    themes: Vec<Theme>,
    index: usize,
    /// Cached extracted palettes for discovered wallpapers in `~/.local/share/wallpapers/`.
    wallpapers: HashMap<PathBuf, CachedWallpaper>,
    /// Optional custom image loaded via `theme <path>` outside the wallpapers directory.
    custom: Option<CachedWallpaper>,
    /// User-chosen Light/Dark overrides keyed by theme id.
    appearance_overrides: HashMap<String, Appearance>,
}

impl ThemeService {
    fn current(&self) -> &Theme {
        &self.themes[self.index.min(self.themes.len() - 1)]
    }

    fn saved_state(&self) -> SavedState {
        let current = self.current();
        let appearance = self.appearance_overrides.get(&current.id).copied();
        SavedState {
            target: current.id.clone(),
            appearance,
        }
    }

    fn apply_appearance_to_current(&mut self, mode: Appearance) {
        let current = self.current().clone();
        if !current.generated {
            // For built-in Ayu presets, toggle between Ayu Dark and Ayu Light.
            let target = match mode {
                Appearance::Dark => "ayu-dark",
                Appearance::Light => "ayu-light",
            };
            if let Some(idx) = self.themes.iter().position(|t| t.id == target) {
                self.index = idx;
            }
            return;
        }

        let path = PathBuf::from(current.wallpaper_path());
        let extracted = self
            .wallpapers
            .get(&path)
            .map(|c| &c.extracted)
            .or_else(|| {
                self.custom
                    .as_ref()
                    .filter(|c| c.path == path)
                    .map(|c| &c.extracted)
            })
            .cloned();

        if let Some(extracted) = extracted {
            if mode == extracted.detected {
                self.appearance_overrides.remove(&current.id);
            } else {
                self.appearance_overrides.insert(current.id.clone(), mode);
            }
            let idx = self.index;
            self.themes[idx].appearance = mode;
            self.themes[idx].colors = extracted.build_palette(mode);
        }
    }

    fn rebuild_themes(&mut self, active_id: Option<&str>) {
        let mut list = Vec::new();

        if let Some(custom) = &self.custom {
            let path_string = custom.path.to_string_lossy().into_owned();
            let id = format!("{CUSTOM_PREFIX}{path_string}");
            let mode = self
                .appearance_overrides
                .get(&id)
                .copied()
                .unwrap_or(custom.extracted.detected);
            list.push(Theme {
                id,
                name: display_name_from_path(&custom.path),
                appearance: mode,
                wallpaper: path_string,
                colors: custom.extracted.build_palette(mode),
                generated: true,
            });
        }

        let mut discovered: Vec<&CachedWallpaper> = self.wallpapers.values().collect();
        discovered.sort_by(|a, b| a.path.file_name().cmp(&b.path.file_name()));

        let mut used_ids: HashSet<String> = HashSet::new();
        for entry in discovered {
            let base_id = slug_from_path(&entry.path);
            let id = if used_ids.insert(base_id.clone()) {
                base_id
            } else {
                let ext = entry
                    .path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("img")
                    .to_ascii_lowercase();
                let alt = format!("{base_id}-{ext}");
                used_ids.insert(alt.clone());
                alt
            };

            let mode = self
                .appearance_overrides
                .get(&id)
                .copied()
                .unwrap_or(entry.extracted.detected);

            list.push(Theme {
                id,
                name: display_name_from_path(&entry.path),
                appearance: mode,
                wallpaper: entry.path.to_string_lossy().into_owned(),
                colors: entry.extracted.build_palette(mode),
                generated: true,
            });
        }

        // Fallback wallpapers for static presets so they always have a valid image.
        let fallback_dark = list
            .iter()
            .find(|t| t.appearance == Appearance::Dark)
            .or_else(|| list.first())
            .map(|t| t.wallpaper.clone())
            .unwrap_or_else(|| String::from("spiderverse.jpg"));
        let fallback_light = list
            .iter()
            .find(|t| t.appearance == Appearance::Light)
            .or_else(|| list.first())
            .map(|t| t.wallpaper.clone())
            .unwrap_or_else(|| String::from("IMG_1799.png"));

        list.extend(builtin_presets(&fallback_dark, &fallback_light));

        self.themes = list;
        if let Some(target) = active_id {
            if let Some(idx) = self.themes.iter().position(|t| t.id == target) {
                self.index = idx;
                return;
            }
        }
        self.index = self.index.min(self.themes.len().saturating_sub(1));
    }
}

impl Service for ThemeService {
    fn new() -> Self {
        let mut wallpapers = HashMap::new();
        for (path, modified) in scan_wallpaper_dir() {
            if let Some(extracted) = ExtractedImage::from_path(&path) {
                wallpapers.insert(
                    path.clone(),
                    CachedWallpaper {
                        path,
                        modified,
                        extracted,
                    },
                );
            }
        }

        let saved = load_state();
        let mut custom = None;
        let mut appearance_overrides = HashMap::new();

        if let Some(ref saved) = saved {
            if let Some(mode) = saved.appearance {
                appearance_overrides.insert(saved.target.clone(), mode);
            }
            if let Some(raw_path) = saved.target.strip_prefix(CUSTOM_PREFIX) {
                let path = PathBuf::from(raw_path);
                if !wallpapers.contains_key(&path) {
                    if let Some(extracted) = ExtractedImage::from_path(&path) {
                        custom = Some(CachedWallpaper {
                            modified: file_modified(&path),
                            path,
                            extracted,
                        });
                    }
                }
            }
        }

        let mut service = Self {
            themes: Vec::new(),
            index: 0,
            wallpapers,
            custom,
            appearance_overrides,
        };

        let saved_target = saved.as_ref().map(|s| s.target.as_str());
        service.rebuild_themes(saved_target);
        service
    }

    fn listen() {
        loop {
            thread::sleep(Duration::from_secs(2));

            let disk_entries = scan_wallpaper_dir();
            let (existing_sig, custom_sig) = {
                let state = Self::read();
                let sigs: HashMap<PathBuf, Option<SystemTime>> = state
                    .wallpapers
                    .iter()
                    .map(|(p, c)| (p.clone(), c.modified))
                    .collect();
                let custom = state
                    .custom
                    .as_ref()
                    .map(|c| (c.path.clone(), c.modified));
                (sigs, custom)
            };

            let disk_map: HashMap<PathBuf, Option<SystemTime>> = disk_entries.into_iter().collect();

            let mut to_decode = Vec::new();
            for (path, modified) in &disk_map {
                if existing_sig.get(path) != Some(modified) {
                    to_decode.push((path.clone(), *modified));
                }
            }

            let removed: Vec<PathBuf> = existing_sig
                .keys()
                .filter(|path| !disk_map.contains_key(*path))
                .cloned()
                .collect();

            let custom_reload = custom_sig.and_then(|(path, old_mod)| {
                let now_mod = file_modified(&path);
                if now_mod.is_some() && now_mod != old_mod {
                    ExtractedImage::from_path(&path).map(|extracted| CachedWallpaper {
                        path,
                        modified: now_mod,
                        extracted,
                    })
                } else {
                    None
                }
            });

            if to_decode.is_empty() && removed.is_empty() && custom_reload.is_none() {
                continue;
            }

            // Decode outside the service lock so rendering never stalls.
            let decoded: Vec<CachedWallpaper> = to_decode
                .into_iter()
                .filter_map(|(path, modified)| {
                    ExtractedImage::from_path(&path).map(|extracted| CachedWallpaper {
                        path,
                        modified,
                        extracted,
                    })
                })
                .collect();

            let mut state = Self::write();
            let active_id = state.current().id.clone();

            for path in removed {
                state.wallpapers.remove(&path);
            }
            for entry in decoded {
                state.wallpapers.insert(entry.path.clone(), entry);
            }
            if let Some(updated) = custom_reload {
                state.custom = Some(updated);
            }

            state.rebuild_themes(Some(&active_id));
        }
    }
}

pub fn ipc_theme(args: &[String]) -> String {
    if args.is_empty() {
        let current = Theme::current();
        let all = Theme::all();
        let lines: Vec<String> = all
            .iter()
            .map(|t| {
                let marker = if t.id == current.id { "*" } else { " " };
                let kind = if t.generated { "auto" } else { "preset" };
                format!("{marker} {} ({}, {kind})", t.id, t.appearance.label())
            })
            .collect();
        return lines.join("\n");
    }

    let appearance = args.get(1).and_then(|s| Appearance::parse(s));
    let target = args[0].trim();

    let looks_like_path = target.starts_with('/')
        || target.starts_with("~/")
        || target.starts_with("./")
        || target.starts_with("../")
        || Path::new(&resolve_wallpaper(target)).is_file();

    let result = if looks_like_path {
        Theme::select_image(target, appearance)
    } else {
        Theme::select_by_id_with_appearance(target, appearance)
    };

    match result {
        Ok(theme) => format!("theme set to {} ({})", theme.name, theme.appearance.label()),
        Err(err) => err,
    }
}

pub fn ipc_next_theme(_: &[String]) -> String {
    let theme = Theme::next();
    format!("theme set to {} ({})", theme.name, theme.appearance.label())
}

pub fn ipc_toggle_appearance(_: &[String]) -> String {
    let theme = Theme::toggle_appearance();
    format!("theme set to {} ({})", theme.name, theme.appearance.label())
}

// ---------------------------------------------------------------------------
// Wallpaper Discovery & Persistence
// ---------------------------------------------------------------------------

fn home_dir() -> String {
    std::env::var("HOME").unwrap_or_else(|_| String::from("/home/caleb"))
}

fn wallpapers_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("wallpapers");
        }
    }
    PathBuf::from(home_dir())
        .join(".local")
        .join("share")
        .join("wallpapers")
}

fn resolve_wallpaper(spec: &str) -> String {
    if spec.starts_with('/') {
        return String::from(spec);
    }
    let home = home_dir();
    if let Some(rest) = spec.strip_prefix("~/") {
        return format!("{home}/{rest}");
    }
    wallpapers_dir().join(spec).to_string_lossy().into_owned()
}

fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "svg"
            )
        })
}

fn scan_wallpaper_dir() -> Vec<(PathBuf, Option<SystemTime>)> {
    let dir = wallpapers_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !is_supported_image(&path) {
            continue;
        }
        // `metadata` follows symlinks (important for Home Manager links).
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        out.push((path, meta.modified().ok()));
    }
    out.sort_by(|a, b| a.0.file_name().cmp(&b.0.file_name()));
    out
}

fn file_modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn slug_from_path(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("wallpaper");

    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        String::from("wallpaper")
    } else {
        slug
    }
}

fn display_name_from_path(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Wallpaper");

    let words: Vec<String> = stem
        .split(|c: char| c == '-' || c == '_' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .map(|word| {
            // Keep acronyms like "IMG" or numbers intact; title-case regular words.
            if word.len() <= 4 && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
                word.to_string()
            } else {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => {
                        let mut out = first.to_uppercase().to_string();
                        out.push_str(&chars.as_str().to_lowercase());
                        out
                    }
                    None => String::new(),
                }
            }
        })
        .collect();

    if words.is_empty() {
        String::from("Wallpaper")
    } else {
        words.join(" ")
    }
}

fn state_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("amane").join("theme");
        }
    }
    PathBuf::from(home_dir())
        .join(".local")
        .join("state")
        .join("amane")
        .join("theme")
}

fn load_state() -> Option<SavedState> {
    let text = fs::read_to_string(state_path()).ok()?;
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let target = lines.next()?.to_string();
    let appearance = lines.next().and_then(Appearance::parse);
    Some(SavedState { target, appearance })
}

fn save_state(saved: &SavedState) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let content = match saved.appearance {
        Some(mode) => format!("{}\n{}\n", saved.target, mode.as_str()),
        None => format!("{}\n", saved.target),
    };
    let _ = fs::write(path, content);
}

// ---------------------------------------------------------------------------
// Image-to-Palette Synthesizer
// ---------------------------------------------------------------------------

/// Weighted average CIE L* across coverage-ranked quantized colors.
fn weighted_cie_lightness(colors: &[Color]) -> f32 {
    if colors.is_empty() {
        return 0.0;
    }
    let len = colors.len() as f32;
    let mut weighted_l = 0.0_f32;
    let mut total_w = 0.0_f32;
    for (idx, &color) in colors.iter().enumerate() {
        // Earlier buckets represent more pixels in median-cut output.
        let weight = len - idx as f32;
        weighted_l += cie_lightness(color) * weight;
        total_w += weight;
    }
    weighted_l / total_w.max(1.0)
}

/// Decides Dark vs Light from coverage-ranked quantized colors using CIE L*
/// (50.0 is perceptual middle grey, matching `amane::Palette::light()`).
fn detect_appearance(colors: &[Color]) -> Appearance {
    if weighted_cie_lightness(colors) >= 50.0 {
        Appearance::Light
    } else {
        Appearance::Dark
    }
}

/// Synthesizes a cohesive, WCAG-readable 25-color UI palette from quantized image colors.
fn synthesize_palette(colors: &[Color], appearance: Appearance) -> Palette {
    let hsls: Vec<(f32, f32, f32)> = colors.iter().copied().map(rgb_to_hsl).collect();

    let (base_hue, avg_sat) = pick_atmosphere_hue(&hsls, appearance);
    let tint_s = match appearance {
        Appearance::Dark => {
            if avg_sat < 0.06 {
                0.04
            } else {
                (avg_sat * 0.48).clamp(0.10, 0.28)
            }
        }
        Appearance::Light => {
            if avg_sat < 0.06 {
                0.03
            } else {
                (avg_sat * 0.30).clamp(0.06, 0.16)
            }
        }
    };

    // Base surfaces first so accents can be contrast-checked directly against them.
    let (bg_rgb, surface, surface_active, field, fg, raw_fg_muted) = match appearance {
        Appearance::Dark => (
            hsl_to_rgb(base_hue, tint_s, 0.09),
            hsl_to_rgb(base_hue, tint_s, 0.14),
            hsl_to_rgb(base_hue, (tint_s * 1.15).min(0.32), 0.21),
            hsl_to_rgb(base_hue, tint_s, 0.07),
            hsl_to_rgb(base_hue, (tint_s * 0.40).min(0.14), 0.94),
            hsl_to_rgb(base_hue, (tint_s * 0.55).min(0.18), 0.66),
        ),
        Appearance::Light => (
            hsl_to_rgb(base_hue, tint_s, 0.95),
            hsl_to_rgb(base_hue, tint_s, 0.90),
            hsl_to_rgb(base_hue, (tint_s * 1.15).min(0.22), 0.84),
            hsl_to_rgb(base_hue, (tint_s * 0.60).min(0.10), 0.98),
            hsl_to_rgb(base_hue, (tint_s * 1.30).min(0.28), 0.16),
            hsl_to_rgb(base_hue, (tint_s * 1.00).min(0.20), 0.37),
        ),
    };
    let fg_muted = ensure_contrast(raw_fg_muted, surface, 4.6, appearance == Appearance::Dark);

    let (accent_h, accent_s) = pick_primary_accent(&hsls, base_hue);
    let accent = tune_accent(accent_h, accent_s, surface, appearance, false);

    let (sec_h, sec_s) = pick_secondary_accent(&hsls, accent_h, accent_s);
    let accent_secondary = tune_accent(sec_h, sec_s, surface, appearance, true);

    let on_accent = best_text_on(accent, field, Color::WHITE);

    let (success, warning, danger) = match appearance {
        Appearance::Dark => (
            ensure_contrast(hsl_to_rgb(142.0, 0.58, 0.66), surface, 4.5, true),
            ensure_contrast(hsl_to_rgb(34.0, 0.86, 0.68), surface, 4.5, true),
            ensure_contrast(hsl_to_rgb(353.0, 0.82, 0.65), surface, 4.5, true),
        ),
        Appearance::Light => (
            ensure_contrast(hsl_to_rgb(148.0, 0.56, 0.34), surface, 4.5, false),
            ensure_contrast(hsl_to_rgb(32.0, 0.82, 0.40), surface, 4.5, false),
            ensure_contrast(hsl_to_rgb(358.0, 0.68, 0.46), surface, 4.5, false),
        ),
    };

    // If primary accent sits close to red/danger, highlight active workspaces with
    // the secondary accent so urgent (danger) badges stay visually distinct.
    let workspace_active = if hue_distance(accent_h, 354.0) < 24.0 {
        accent_secondary
    } else {
        accent
    };

    match appearance {
        Appearance::Dark => {
            let bar_fg = hsl_to_rgb(base_hue, (tint_s * 0.35).min(0.12), 0.96);
            Palette {
                bg: with_alpha(bg_rgb, 0xf2),
                surface,
                surface_active,
                field,
                border: with_alpha(hsl_to_rgb(base_hue, (tint_s * 0.90).min(0.35), 0.64), 0x3e),
                border_focus: accent,
                fg,
                fg_muted,
                on_accent,
                accent,
                accent_secondary,
                success,
                warning,
                danger,
                bar_bg: with_alpha(bg_rgb, 0xb8),
                bar_border: with_alpha(accent_secondary, 0x2c),
                bar_fg,
                bar_fg_muted: with_alpha(bar_fg, 0x70),
                bar_pill_active: with_alpha(accent, 0x46),
                workspace_active,
                workspace_inactive: with_alpha(bar_fg, 0x60),
                workspace_urgent: danger,
                scrim: with_alpha(hsl_to_rgb(base_hue, tint_s, 0.06), 0x7c),
                lock_card: with_alpha(bg_rgb, 0xce),
                shadow: Color::rgba(0x00, 0x00, 0x00, 0x8a),
            }
        }
        Appearance::Light => Palette {
            bg: with_alpha(bg_rgb, 0xf3),
            surface,
            surface_active,
            field,
            border: with_alpha(fg, 0x24),
            border_focus: accent,
            fg,
            fg_muted,
            on_accent,
            accent,
            accent_secondary,
            success,
            warning,
            danger,
            bar_bg: with_alpha(bg_rgb, 0xc6),
            bar_border: with_alpha(fg, 0x1e),
            bar_fg: fg,
            bar_fg_muted: with_alpha(fg, 0x64),
            bar_pill_active: with_alpha(accent, 0x2e),
            workspace_active,
            workspace_inactive: with_alpha(fg, 0x44),
            workspace_urgent: danger,
            scrim: with_alpha(bg_rgb, 0x66),
            lock_card: with_alpha(hsl_to_rgb(base_hue, (tint_s * 0.80).min(0.14), 0.97), 0xd6),
            shadow: with_alpha(hsl_to_rgb(base_hue, (tint_s * 1.20).min(0.26), 0.14), 0x36),
        },
    }
}

fn pick_atmosphere_hue(hsls: &[(f32, f32, f32)], appearance: Appearance) -> (f32, f32) {
    let len = hsls.len() as f32;
    let mut sin_sum = 0.0_f32;
    let mut cos_sum = 0.0_f32;
    let mut sat_sum = 0.0_f32;
    let mut weight_sum = 0.0_f32;

    for (idx, &(h, s, l)) in hsls.iter().enumerate() {
        let coverage = len - idx as f32;
        let band_bias = match appearance {
            Appearance::Dark => {
                if l <= 0.45 {
                    1.6
                } else {
                    0.5
                }
            }
            Appearance::Light => {
                if l >= 0.45 {
                    1.6
                } else {
                    0.6
                }
            }
        };
        let w = coverage * band_bias * s.max(0.04);
        let rad = h.to_radians();
        sin_sum += rad.sin() * w;
        cos_sum += rad.cos() * w;
        sat_sum += s * coverage;
        weight_sum += coverage;
    }

    let avg_sat = sat_sum / weight_sum.max(1.0);
    let hue = if sin_sum.abs() < 1e-5 && cos_sum.abs() < 1e-5 {
        215.0
    } else {
        sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0)
    };
    (hue, avg_sat)
}

fn accent_score(idx: usize, len: usize, s: f32, l: f32) -> f32 {
    // Reject near-black and near-white highlights that carry noisy hues.
    if !(0.12..=0.88).contains(&l) {
        return 0.0;
    }
    let mid_l = 1.0 - ((l - 0.50).abs() * 1.8).clamp(0.0, 1.0);
    let coverage = 0.72 + 0.28 * (1.0 - (idx as f32 / len.max(1) as f32));
    s * (0.62 + 0.38 * mid_l) * coverage
}

fn pick_primary_accent(hsls: &[(f32, f32, f32)], fallback_hue: f32) -> (f32, f32) {
    let mut best: Option<(f32, f32, f32)> = None;
    for (idx, &(h, s, l)) in hsls.iter().enumerate() {
        let score = accent_score(idx, hsls.len(), s, l);
        if score > best.map_or(0.0, |b| b.2) {
            best = Some((h, s, score));
        }
    }

    match best {
        Some((h, s, _)) if s >= 0.12 => (h, s),
        _ => (fallback_hue, 0.45),
    }
}

fn pick_secondary_accent(
    hsls: &[(f32, f32, f32)],
    primary_h: f32,
    primary_s: f32,
) -> (f32, f32) {
    let mut best: Option<(f32, f32, f32)> = None;
    for (idx, &(h, s, l)) in hsls.iter().enumerate() {
        let dist = hue_distance(h, primary_h);
        if dist < 35.0 {
            continue;
        }
        let base = accent_score(idx, hsls.len(), s, l);
        let sep_bonus = 0.85 + 0.30 * (dist.min(130.0) / 130.0);
        let score = base * sep_bonus;
        if score > best.map_or(0.0, |b| b.2) {
            best = Some((h, s, score));
        }
    }

    match best {
        Some((h, s, _)) if s >= 0.14 => (h, s),
        _ => ((primary_h + 48.0).rem_euclid(360.0), (primary_s * 0.85).clamp(0.35, 0.72)),
    }
}

fn tune_accent(
    hue: f32,
    sat: f32,
    surface: Color,
    appearance: Appearance,
    secondary: bool,
) -> Color {
    let (s, l, prefer_lighter) = match appearance {
        Appearance::Dark => {
            let s = if secondary {
                sat.clamp(0.42, 0.78)
            } else {
                sat.clamp(0.50, 0.85)
            };
            let l = if secondary { 0.72 } else { 0.64 };
            (s, l, true)
        }
        Appearance::Light => {
            let s = if secondary {
                sat.clamp(0.38, 0.72)
            } else {
                sat.clamp(0.46, 0.80)
            };
            let l = if secondary { 0.42 } else { 0.38 };
            (s, l, false)
        }
    };
    ensure_contrast(hsl_to_rgb(hue, s, l), surface, 4.5, prefer_lighter)
}

fn with_alpha(c: Color, alpha: u8) -> Color {
    Color::rgba(c.red(), c.green(), c.blue(), alpha)
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let diff = (a - b).abs() % 360.0;
    if diff > 180.0 { 360.0 - diff } else { diff }
}

fn best_text_on(bg: Color, dark: Color, light: Color) -> Color {
    if contrast_ratio(light, bg) >= contrast_ratio(dark, bg) {
        light
    } else {
        dark
    }
}

fn ensure_contrast(color: Color, against: Color, min_ratio: f32, prefer_lighter: bool) -> Color {
    if contrast_ratio(color, against) >= min_ratio {
        return color;
    }
    let (h, s, mut l) = rgb_to_hsl(color);
    let step = if prefer_lighter { 0.02 } else { -0.02 };
    for _ in 0..45 {
        l = (l + step).clamp(0.05, 0.96);
        let candidate = hsl_to_rgb(h, s, l);
        if contrast_ratio(candidate, against) >= min_ratio {
            return candidate;
        }
    }
    hsl_to_rgb(h, s, l)
}

fn rgb_to_hsl(c: Color) -> (f32, f32, f32) {
    let r = f32::from(c.red()) / 255.0;
    let g = f32::from(c.green()) / 255.0;
    let b = f32::from(c.blue()) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let delta = max - min;

    if delta < 1e-6 {
        return (0.0, 0.0, l);
    }

    let s = if l > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };

    let mut h = if (max - r).abs() < 1e-6 {
        ((g - b) / delta) % 6.0
    } else if (max - g).abs() < 1e-6 {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };

    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }

    (h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;

    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color::rgb(
        ((r + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn relative_luminance(c: Color) -> f32 {
    let lin = |ch: u8| {
        let v = f32::from(ch) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.red()) + 0.7152 * lin(c.green()) + 0.0722 * lin(c.blue())
}

fn cie_lightness(c: Color) -> f32 {
    let y = relative_luminance(c);
    if y <= 216.0 / 24389.0 {
        y * 24389.0 / 27.0
    } else {
        116.0 * y.cbrt() - 16.0
    }
}

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

// ---------------------------------------------------------------------------
// Built-in Static Presets (non-wallpaper editor themes)
// ---------------------------------------------------------------------------

fn builtin_presets(dark_wallpaper: &str, light_wallpaper: &str) -> Vec<Theme> {
    vec![
        Theme {
            id: String::from("ayu-dark"),
            name: String::from("Ayu Dark"),
            appearance: Appearance::Dark,
            wallpaper: String::from(dark_wallpaper),
            generated: false,
            colors: Palette {
                bg: Color::rgba(0x0d, 0x10, 0x17, 0xf4),
                surface: Color::rgb(0x15, 0x1a, 0x23),
                surface_active: Color::rgb(0x1e, 0x25, 0x33),
                field: Color::rgb(0x0b, 0x0e, 0x14),
                border: Color::rgba(0xbf, 0xbd, 0xb6, 0x24),
                border_focus: Color::rgb(0x39, 0xba, 0xe6),
                fg: Color::rgb(0xbf, 0xbd, 0xb6),
                fg_muted: Color::rgb(0x7c, 0x84, 0x91),
                on_accent: Color::rgb(0x0b, 0x0e, 0x14),
                accent: Color::rgb(0x39, 0xba, 0xe6),
                accent_secondary: Color::rgb(0xd2, 0xa6, 0xff),
                success: Color::rgb(0xaa, 0xd9, 0x4c),
                warning: Color::rgb(0xff, 0xb4, 0x54),
                danger: Color::rgb(0xd9, 0x57, 0x57),
                bar_bg: Color::rgba(0x0d, 0x10, 0x17, 0xbd),
                bar_border: Color::rgba(0x39, 0xba, 0xe6, 0x24),
                bar_fg: Color::rgb(0xe6, 0xe4, 0xde),
                bar_fg_muted: Color::rgba(0xbf, 0xbd, 0xb6, 0x6b),
                bar_pill_active: Color::rgba(0x39, 0xba, 0xe6, 0x38),
                workspace_active: Color::rgb(0x39, 0xba, 0xe6),
                workspace_inactive: Color::rgba(0xe6, 0xe4, 0xde, 0x55),
                workspace_urgent: Color::rgb(0xd9, 0x57, 0x57),
                scrim: Color::rgba(0x08, 0x0a, 0x0f, 0x80),
                lock_card: Color::rgba(0x0d, 0x10, 0x17, 0xd0),
                shadow: Color::rgba(0x00, 0x00, 0x00, 0x8c),
            },
        },
        Theme {
            id: String::from("ayu-light"),
            name: String::from("Ayu Light"),
            appearance: Appearance::Light,
            wallpaper: String::from(light_wallpaper),
            generated: false,
            colors: Palette {
                bg: Color::rgba(0xf8, 0xf9, 0xfa, 0xf4),
                surface: Color::rgb(0xed, 0xf0, 0xf3),
                surface_active: Color::rgb(0xdf, 0xe6, 0xec),
                field: Color::rgb(0xff, 0xff, 0xff),
                border: Color::rgba(0x5c, 0x61, 0x66, 0x24),
                border_focus: Color::rgb(0x39, 0x9e, 0xe6),
                fg: Color::rgb(0x3a, 0x40, 0x46),
                fg_muted: Color::rgb(0x78, 0x80, 0x8a),
                on_accent: Color::rgb(0xff, 0xff, 0xff),
                accent: Color::rgb(0x39, 0x9e, 0xe6),
                accent_secondary: Color::rgb(0xa3, 0x7a, 0xcc),
                success: Color::rgb(0x6c, 0x9a, 0x00),
                warning: Color::rgb(0xe6, 0x8a, 0x00),
                danger: Color::rgb(0xe6, 0x50, 0x50),
                bar_bg: Color::rgba(0xf8, 0xf9, 0xfa, 0xc8),
                bar_border: Color::rgba(0x3a, 0x40, 0x46, 0x1c),
                bar_fg: Color::rgb(0x2f, 0x35, 0x3b),
                bar_fg_muted: Color::rgba(0x2f, 0x35, 0x3b, 0x60),
                bar_pill_active: Color::rgba(0x39, 0x9e, 0xe6, 0x2e),
                workspace_active: Color::rgb(0x39, 0x9e, 0xe6),
                workspace_inactive: Color::rgba(0x2f, 0x35, 0x3b, 0x40),
                workspace_urgent: Color::rgb(0xe6, 0x50, 0x50),
                scrim: Color::rgba(0xf8, 0xf9, 0xfa, 0x66),
                lock_card: Color::rgba(0xfc, 0xfd, 0xfe, 0xd8),
                shadow: Color::rgba(0x1a, 0x20, 0x28, 0x32),
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_readable_palettes_for_repo_images() {
        let images_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../images");
        for name in ["beyond.jpg", "spiderverse.jpg", "IMG_1799.png"] {
            let path = images_dir.join(name);
            let extracted = ExtractedImage::from_path(&path)
                .unwrap_or_else(|| panic!("failed to decode {}", path.display()));
            let avg_l = weighted_cie_lightness(&extracted.colors);
            for mode in [extracted.detected, extracted.detected.toggle()] {
                let palette = extracted.build_palette(mode);
                let fg_ratio = contrast_ratio(palette.fg, palette.surface);
                let muted_ratio = contrast_ratio(palette.fg_muted, palette.surface);
                let accent_ratio = contrast_ratio(palette.accent, palette.surface);
                let secondary_ratio = contrast_ratio(palette.accent_secondary, palette.surface);
                let on_accent_ratio = contrast_ratio(palette.on_accent, palette.accent);

                if mode == extracted.detected {
                    eprintln!(
                        "{name}: {:?} (L*={avg_l:.1}) | bg={} surface={} accent={} secondary={} fg={} (fg={fg_ratio:.1}:1 accent={accent_ratio:.1}:1 on_accent={on_accent_ratio:.1}:1)",
                        mode,
                        palette.bg.hex(),
                        palette.surface.hex(),
                        palette.accent.hex(),
                        palette.accent_secondary.hex(),
                        palette.fg.hex(),
                    );
                }

                assert!(fg_ratio >= 7.0, "{name} ({mode:?}) fg contrast too low: {fg_ratio}");
                assert!(muted_ratio >= 4.5, "{name} ({mode:?}) fg_muted contrast too low: {muted_ratio}");
                assert!(accent_ratio >= 4.5, "{name} ({mode:?}) accent contrast too low: {accent_ratio}");
                assert!(secondary_ratio >= 4.5, "{name} ({mode:?}) secondary contrast too low: {secondary_ratio}");
                assert!(on_accent_ratio >= 4.5, "{name} ({mode:?}) on_accent contrast too low: {on_accent_ratio}");
            }
        }
    }

    #[test]
    fn slug_and_display_name() {
        assert_eq!(slug_from_path(Path::new("/a/beyond.jpg")), "beyond");
        assert_eq!(slug_from_path(Path::new("/a/IMG_1799.png")), "img-1799");
        assert_eq!(display_name_from_path(Path::new("/a/beyond.jpg")), "Beyond");
        assert_eq!(display_name_from_path(Path::new("/a/IMG_1799.png")), "IMG 1799");
        assert_eq!(
            display_name_from_path(Path::new("/a/cool_mountain-view.png")),
            "Cool Mountain View"
        );
    }
}
