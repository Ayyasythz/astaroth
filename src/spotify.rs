use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::process::Command;

const SEP: char = '\u{1f}';

// `if ... is running` guards the tell block so polling never launches Spotify.
const POLL: &str = r#"
if application "Spotify" is running then
  tell application "Spotify"
    set s to player state as string
    if s is "stopped" then return "stopped"
    set t to current track
    set d to character id 31
    return s & d & (id of t) & d & (name of t) & d & (artist of t) & d & (album of t) & d & ((duration of t) as string) & d & ((player position) as string) & d & (artwork url of t)
  end tell
else
  return "closed"
end if
"#;

#[derive(Clone, Serialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
    pub artwork: String,
}

#[derive(Clone, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Playback {
    Closed,
    Stopped,
    Active {
        playing: bool,
        position_ms: f64,
        at_ms: f64,
        track: Track,
    },
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

// AppleScript formats reals with the system locale, e.g. "12,5" in id_ID.
fn num(s: &str) -> f64 {
    s.trim().replace(',', ".").parse().unwrap_or(0.0)
}

async fn osascript(script: &str) -> Result<String, String> {
    let out = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

pub async fn poll() -> Result<Playback, String> {
    let before = now_ms();
    let out = osascript(POLL).await?;
    let at_ms = (before + now_ms()) / 2.0;

    match out.as_str() {
        "closed" => return Ok(Playback::Closed),
        "stopped" => return Ok(Playback::Stopped),
        _ => {}
    }

    let f: Vec<&str> = out.split(SEP).collect();
    if f.len() < 8 {
        return Err(format!("unexpected output: {out}"));
    }
    Ok(Playback::Active {
        playing: f[0] == "playing",
        position_ms: num(f[6]) * 1000.0,
        at_ms,
        track: Track {
            id: f[1].to_string(),
            name: f[2].to_string(),
            artist: f[3].to_string(),
            album: f[4].to_string(),
            duration_ms: num(f[5]) as u64,
            artwork: f[7].to_string(),
        },
    })
}

pub async fn control(action: &str) -> Result<(), String> {
    let cmd = match action {
        "playpause" => "playpause",
        "next" => "next track",
        "previous" => "previous track",
        _ => return Err(format!("unknown action: {action}")),
    };
    osascript(&format!("tell application \"Spotify\" to {cmd}"))
        .await
        .map(|_| ())
}
