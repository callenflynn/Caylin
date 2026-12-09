use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run() -> bool {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("debug") if args.next().as_deref() == Some("screenshot") => {
            capture_debug_bundle();
            true
        }
        Some("settings") => {
            settings(args.collect());
            true
        }
        _ => false,
    }
}

fn settings(args: Vec<String>) {
    match args.first().map(String::as_str) {
        None | Some("help") => print_settings_help(),
        Some("path") => println!("{}", crate::config::user_config_path().display()),
        Some("show") => show_settings(),
        Some("init") => {
            init_settings();
        }
        Some("edit") => edit_settings(),
        Some(command) => {
            eprintln!("Caylin settings: unknown command '{command}'");
            print_settings_help();
        }
    }
}

fn print_settings_help() {
    println!(
        "Caylin settings\n\n  caylin settings path   Print the settings file path\n  caylin settings show   Print the active settings\n  caylin settings init   Create the default settings file\n  caylin settings edit   Open the settings file in $VISUAL or $EDITOR"
    );
}

fn show_settings() {
    let path = crate::config::user_config_path();
    match fs::read_to_string(&path) {
        Ok(contents) => {
            println!("# {}\n{}", path.display(), contents);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("No user settings file exists at {}.", path.display());
            println!("Run: caylin settings init");
        }
        Err(error) => eprintln!(
            "Caylin settings: could not read {}: {error}",
            path.display()
        ),
    }
}

fn init_settings() -> Option<PathBuf> {
    let path = crate::config::user_config_path();
    if path.exists() {
        println!("Settings already exist: {}", path.display());
        return Some(path);
    }

    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!(
                "Caylin settings: could not create {}: {error}",
                parent.display()
            );
            return None;
        }
    }

    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => {
            if let Err(error) = file.write_all(crate::config::DEFAULT_CONFIG.as_bytes()) {
                eprintln!(
                    "Caylin settings: could not write {}: {error}",
                    path.display()
                );
                return None;
            }
            println!("Created settings: {}", path.display());
            Some(path)
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Some(path),
        Err(error) => {
            eprintln!(
                "Caylin settings: could not create {}: {error}",
                path.display()
            );
            None
        }
    }
}

fn edit_settings() {
    let Some(path) = init_settings() else {
        return;
    };
    let editor = env::var("VISUAL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| env::var("EDITOR").ok())
        .unwrap_or_else(|| "vi".to_string());
    let status = Command::new("sh")
        .arg("-c")
        .arg("exec \"$0\" \"$1\"")
        .arg(&editor)
        .arg(&path)
        .status();
    if let Err(error) = status {
        eprintln!("Caylin settings: could not start {editor}: {error}");
    }
}

fn debug_root() -> PathBuf {
    if let Some(path) = env::var_os("CAYLIN_DEBUG_DIR") {
        return PathBuf::from(path);
    }

    let state_home = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    state_home.join("caylin/debug")
}

fn timestamp() -> String {
    Command::new("date")
        .args(["+%Y-%m-%d_%H-%M-%S"])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            let seconds = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or_default();
            seconds.to_string()
        })
}

fn capture_debug_bundle() {
    let directory = debug_root().join(timestamp());
    if let Err(error) = fs::create_dir_all(&directory) {
        eprintln!(
            "Caylin debug: could not create {}: {error}",
            directory.display()
        );
        return;
    }

    let mut log = match File::create(directory.join("caylin.log")) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Caylin debug: could not create log: {error}");
            return;
        }
    };

    let _ = writeln!(log, "Caylin debug bundle");
    let _ = writeln!(log, "directory={}", directory.display());
    let _ = writeln!(log, "caylin_version={}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(
        log,
        "wayland_display={:?}",
        env::var("WAYLAND_DISPLAY").ok()
    );
    let _ = writeln!(
        log,
        "xdg_runtime_dir={:?}",
        env::var("XDG_RUNTIME_DIR").ok()
    );
    let _ = writeln!(log, "gsk_renderer={:?}", env::var("GSK_RENDERER").ok());
    let _ = writeln!(log, "gdk_backend={:?}", env::var("GDK_BACKEND").ok());
    let _ = writeln!(log);

    write_command(&mut log, "hyprctl version", &["hyprctl", "version"]);
    write_command(
        &mut log,
        "hyprctl monitors -j",
        &["hyprctl", "monitors", "-j"],
    );
    write_command(
        &mut log,
        "hyprctl activeworkspace -j",
        &["hyprctl", "activeworkspace", "-j"],
    );
    write_command(
        &mut log,
        "hyprctl getoption general:gaps_out -j",
        &["hyprctl", "getoption", "general:gaps_out", "-j"],
    );
    write_command(
        &mut log,
        "hyprctl getoption general:gaps_in -j",
        &["hyprctl", "getoption", "general:gaps_in", "-j"],
    );
    write_command(&mut log, "hyprctl layers -j", &["hyprctl", "layers", "-j"]);

    let screenshot = directory.join("fullscreen.png");
    let screenshot_log = directory.join("screenshot.log");
    match File::create(&screenshot_log) {
        Ok(stderr) => {
            let result = Command::new("grim")
                .arg(&screenshot)
                .stdout(Stdio::null())
                .stderr(stderr)
                .status();
            match result {
                Ok(status) if status.success() => {
                    let _ = writeln!(log, "screenshot=ok path={}", screenshot.display());
                }
                Ok(status) => {
                    let _ = writeln!(log, "screenshot=grim-exited status={status}");
                }
                Err(error) => {
                    let _ = writeln!(log, "screenshot=grim-unavailable error={error}");
                }
            }
        }
        Err(error) => {
            let _ = writeln!(log, "screenshot-log=unavailable error={error}");
        }
    }

    println!("Caylin debug bundle: {}", directory.display());
}

fn write_command(log: &mut File, name: &str, command: &[&str]) {
    let _ = writeln!(log, "--- {name} ---");
    match Command::new(command[0]).args(&command[1..]).output() {
        Ok(output) => {
            let _ = log.write_all(&output.stdout);
            let _ = log.write_all(&output.stderr);
            if !output.status.success() {
                let _ = writeln!(log, "[exit status: {}]", output.status);
            }
        }
        Err(error) => {
            let _ = writeln!(log, "[could not run command: {error}]");
        }
    }
    let _ = writeln!(log);
}
