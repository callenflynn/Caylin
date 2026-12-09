use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run() -> bool {
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next().as_deref()) {
        (Some("debug"), Some("screenshot")) => {
            capture_debug_bundle();
            true
        }
        _ => false,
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
