use std::fs;
use std::path::PathBuf;

use amane::{Color, Service};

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

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub appearance: Appearance,
    /// Filename inside `~/.local/share/wallpapers/`, `~/...`, or an absolute path.
    pub wallpaper: &'static str,
    pub colors: Palette,
}

impl Theme {
    pub fn wallpaper_path(&self) -> String {
        resolve_wallpaper(self.wallpaper)
    }

    pub fn current() -> &'static Theme {
        let index = ThemeService::read().index;
        &THEMES[index.min(THEMES.len() - 1)]
    }

    pub fn current_index() -> usize {
        ThemeService::read().index.min(THEMES.len() - 1)
    }

    pub fn all() -> &'static [Theme] {
        THEMES
    }

    pub fn select(index: usize) {
        if index >= THEMES.len() {
            return;
        }
        {
            let mut state = ThemeService::write();
            if state.index == index {
                return;
            }
            state.index = index;
        }
        save_theme_id(THEMES[index].id);
    }

    pub fn select_by_id(id: &str) -> Result<&'static Theme, String> {
        let needle = id.trim().to_lowercase();
        let Some(index) = THEMES
            .iter()
            .position(|theme| theme.id.eq_ignore_ascii_case(&needle) || theme.name.eq_ignore_ascii_case(&needle))
        else {
            let names: Vec<&str> = THEMES.iter().map(|t| t.id).collect();
            return Err(format!("unknown theme '{id}'. available: {}", names.join(", ")));
        };
        Self::select(index);
        Ok(&THEMES[index])
    }

    pub fn next() -> &'static Theme {
        let next = (Self::current_index() + 1) % THEMES.len();
        Self::select(next);
        &THEMES[next]
    }
}

pub struct ThemeService {
    index: usize,
}

impl Service for ThemeService {
    fn new() -> Self {
        let index = load_theme_id()
            .and_then(|saved| THEMES.iter().position(|t| t.id == saved))
            .unwrap_or(0);
        Self { index }
    }

    fn listen() {}
}

pub fn ipc_theme(args: &[String]) -> String {
    if args.is_empty() {
        let current = Theme::current();
        let names: Vec<String> = THEMES
            .iter()
            .map(|t| {
                if t.id == current.id {
                    format!("* {}", t.id)
                } else {
                    format!("  {}", t.id)
                }
            })
            .collect();
        return names.join("\n");
    }

    match Theme::select_by_id(&args[0]) {
        Ok(theme) => format!("theme set to {}", theme.name),
        Err(err) => err,
    }
}

pub fn ipc_next_theme(_: &[String]) -> String {
    let theme = Theme::next();
    format!("theme set to {}", theme.name)
}

fn home_dir() -> String {
    std::env::var("HOME").unwrap_or_else(|_| String::from("/home/caleb"))
}

fn resolve_wallpaper(spec: &str) -> String {
    if spec.starts_with('/') {
        return String::from(spec);
    }
    let home = home_dir();
    if let Some(rest) = spec.strip_prefix("~/") {
        return format!("{home}/{rest}");
    }
    format!("{home}/.local/share/wallpapers/{spec}")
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

fn load_theme_id() -> Option<String> {
    let text = fs::read_to_string(state_path()).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(String::from(trimmed))
    }
}

fn save_theme_id(id: &str) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, id);
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "spiderverse",
        name: "Spider-Verse",
        appearance: Appearance::Dark,
        wallpaper: "spiderverse.jpg",
        colors: Palette {
            bg: Color::rgba(0x10, 0x12, 0x1f, 0xf2),
            surface: Color::rgb(0x19, 0x1d, 0x31),
            surface_active: Color::rgb(0x25, 0x2a, 0x45),
            field: Color::rgb(0x0c, 0x0e, 0x19),
            border: Color::rgba(0x7c, 0x85, 0xc2, 0x44),
            border_focus: Color::rgb(0xe8, 0x4a, 0x67),
            fg: Color::rgb(0xed, 0xee, 0xf7),
            fg_muted: Color::rgb(0x96, 0x9b, 0xba),
            on_accent: Color::rgb(0xff, 0xff, 0xff),
            accent: Color::rgb(0xe8, 0x4a, 0x67),
            accent_secondary: Color::rgb(0xd2, 0xa6, 0xff),
            success: Color::rgb(0x7d, 0xd8, 0x9c),
            warning: Color::rgb(0xf6, 0xb8, 0x6b),
            danger: Color::rgb(0xf2, 0x5c, 0x6e),
            bar_bg: Color::rgba(0x0f, 0x12, 0x20, 0xb8),
            bar_border: Color::rgba(0xd2, 0xa6, 0xff, 0x2a),
            bar_fg: Color::rgb(0xf2, 0xf3, 0xfa),
            bar_fg_muted: Color::rgba(0xf2, 0xf3, 0xfa, 0x70),
            bar_pill_active: Color::rgba(0xe8, 0x4a, 0x67, 0x48),
            workspace_active: Color::rgb(0xd2, 0xa6, 0xff),
            workspace_inactive: Color::rgba(0xf2, 0xf3, 0xfa, 0x66),
            workspace_urgent: Color::rgb(0xf2, 0x5c, 0x6e),
            scrim: Color::rgba(0x0a, 0x0c, 0x16, 0x7a),
            lock_card: Color::rgba(0x10, 0x12, 0x1f, 0xcc),
            shadow: Color::rgba(0x00, 0x00, 0x00, 0x88),
        },
    },
    Theme {
        id: "ayu-dark",
        name: "Ayu Dark",
        appearance: Appearance::Dark,
        wallpaper: "spiderverse.jpg",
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
        id: "glacier",
        name: "Glacier",
        appearance: Appearance::Light,
        wallpaper: "IMG_1799.png",
        colors: Palette {
            bg: Color::rgba(0xee, 0xf2, 0xf0, 0xf2),
            surface: Color::rgb(0xe0, 0xe7, 0xe6),
            surface_active: Color::rgb(0xcf, 0xdb, 0xdf),
            field: Color::rgb(0xf7, 0xf9, 0xf8),
            border: Color::rgba(0x1c, 0x2b, 0x38, 0x24),
            border_focus: Color::rgb(0x28, 0x74, 0xa6),
            fg: Color::rgb(0x18, 0x23, 0x2c),
            fg_muted: Color::rgb(0x55, 0x66, 0x74),
            on_accent: Color::rgb(0xf8, 0xfa, 0xfb),
            accent: Color::rgb(0x28, 0x74, 0xa6),
            accent_secondary: Color::rgb(0x4a, 0x6b, 0x8a),
            success: Color::rgb(0x2a, 0x84, 0x58),
            warning: Color::rgb(0xc4, 0x7a, 0x1c),
            danger: Color::rgb(0xc7, 0x42, 0x42),
            bar_bg: Color::rgba(0xee, 0xf2, 0xf0, 0xc4),
            bar_border: Color::rgba(0x18, 0x23, 0x2c, 0x1e),
            bar_fg: Color::rgb(0x18, 0x23, 0x2c),
            bar_fg_muted: Color::rgba(0x18, 0x23, 0x2c, 0x66),
            bar_pill_active: Color::rgba(0x28, 0x74, 0xa6, 0x2e),
            workspace_active: Color::rgb(0x28, 0x74, 0xa6),
            workspace_inactive: Color::rgba(0x18, 0x23, 0x2c, 0x44),
            workspace_urgent: Color::rgb(0xc7, 0x42, 0x42),
            scrim: Color::rgba(0xee, 0xf2, 0xf0, 0x66),
            lock_card: Color::rgba(0xf4, 0xf7, 0xf6, 0xd4),
            shadow: Color::rgba(0x12, 0x1e, 0x28, 0x36),
        },
    },
    Theme {
        id: "ayu-light",
        name: "Ayu Light",
        appearance: Appearance::Light,
        wallpaper: "IMG_1799.png",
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
];
