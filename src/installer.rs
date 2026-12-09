use std::env;
use std::fs;
use std::path::PathBuf;

const CAYLIN_LOAD: &str = r#"loadfile(os.getenv("HOME") .. "/Caylin/hyprland/caylin.lua")()"#;
const CAYLIN_COMMENT: &str = "-- this is necessary for caylin";

fn hyprland_lua_path() -> Option<PathBuf> {
    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config_home.join("hypr/hyprland.lua"))
}

pub fn ensure_hyprland_lua() {
    if env::var("CAYLIN_AUTO_INSTALL").as_deref() == Ok("0") {
        return;
    }

    let Some(path) = hyprland_lua_path() else {
        return;
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        // No Lua config means there is nothing safe to modify. The user may be
        // using legacy hyprland.conf or a different config location.
        return;
    };

    if contents.contains(CAYLIN_LOAD) {
        return;
    }

    let addition = format!("\n\n{CAYLIN_COMMENT}\n{CAYLIN_LOAD}\n");
    if fs::write(&path, format!("{contents}{addition}")).is_ok() {
        eprintln!(
            "Caylin: added its Hyprland Lua integration to {}",
            path.display()
        );
    } else {
        eprintln!("Caylin: could not update {}", path.display());
    }
}
