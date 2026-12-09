use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn outer_gap() -> i32 {
    Command::new("hyprctl")
        .args(["getoption", "general:gaps_out", "-j"])
        .output()
        .ok()
        .and_then(|output| {
            let json: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
            json.get("int")?.as_i64().map(|value| value as i32)
        })
        .unwrap_or_default()
        .max(0)
}

pub fn notch_text() -> String {
    let workspace = Command::new("hyprctl")
        .args(["activeworkspace", "-j"])
        .output()
        .ok()
        .and_then(|output| {
            let json: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
            json.get("name")?.as_str().map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "—".to_string());

    let time = format_local_time();
    format!("{}  ·  {}", workspace, time)
}

fn format_local_time() -> String {
    // Keep the first widget dependency-light. `date` uses the user's locale/timezone.
    Command::new("date")
        .args(["+%H:%M"])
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
            format!("{}:{}", (seconds / 3600) % 24, (seconds / 60) % 60)
        })
}
