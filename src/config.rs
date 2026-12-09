use mlua::{Lua, Table};
use std::env;
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_CONFIG: &str = include_str!("../config/caylin.lua");

#[derive(Clone, Debug)]
pub struct Config {
    pub renderer: String,
    pub reserve_space: bool,
    pub safe_gap: i32,
    pub width: i32,
    pub height: i32,
    pub top_margin: i32,
    pub background: String,
    pub border: String,
    pub foreground: String,
    pub font_size: i32,
    pub font_weight: i32,
    pub poll_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            renderer: "cairo".to_string(),
            reserve_space: true,
            safe_gap: 2,
            width: 240,
            height: 34,
            top_margin: 4,
            background: "#090909".to_string(),
            border: "#292929".to_string(),
            foreground: "#f2f2f2".to_string(),
            font_size: 13,
            font_weight: 600,
            poll_ms: 750,
        }
    }
}

pub fn user_config_path() -> PathBuf {
    if let Ok(path) = env::var("CAYLIN_CONFIG") {
        return PathBuf::from(path);
    }

    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config_home.join("caylin/caylin.lua")
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    paths.push(user_config_path());

    if let Ok(exe) = env::current_exe() {
        for ancestor in exe.ancestors() {
            paths.push(ancestor.join("config/caylin.lua"));
        }
    }

    if let Ok(home) = env::var("XDG_CONFIG_HOME") {
        paths.push(PathBuf::from(home).join("caylin/caylin.lua"));
    } else if let Ok(home) = env::var("HOME") {
        paths.push(PathBuf::from(home).join(".config/caylin/caylin.lua"));
    }

    paths
}

pub fn load() -> Config {
    let Some(path) = candidate_paths().into_iter().find(|path| path.is_file()) else {
        return Config::default();
    };

    let Ok(source) = fs::read_to_string(&path) else {
        eprintln!("Caylin: could not read {}", path.display());
        return Config::default();
    };

    let lua = Lua::new();
    let Ok(table) = lua.load(source).eval::<Table>() else {
        eprintln!("Caylin: could not parse {}", path.display());
        return Config::default();
    };

    let defaults = Config::default();
    Config {
        renderer: table.get("renderer").unwrap_or(defaults.renderer),
        reserve_space: table.get("reserve_space").unwrap_or(defaults.reserve_space),
        safe_gap: table.get("safe_gap").unwrap_or(defaults.safe_gap),
        width: table.get("width").unwrap_or(defaults.width),
        height: table.get("height").unwrap_or(defaults.height),
        top_margin: table.get("top_margin").unwrap_or(defaults.top_margin),
        background: table.get("background").unwrap_or(defaults.background),
        border: table.get("border").unwrap_or(defaults.border),
        foreground: table.get("foreground").unwrap_or(defaults.foreground),
        font_size: table.get("font_size").unwrap_or(defaults.font_size),
        font_weight: table.get("font_weight").unwrap_or(defaults.font_weight),
        poll_ms: table.get("poll_ms").unwrap_or(defaults.poll_ms),
    }
}
