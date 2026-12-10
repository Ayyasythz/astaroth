mod island;
mod lyrics;
mod spotify;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tokio::sync::Notify;

use lyrics::Lyrics;
use spotify::{Playback, Track};

#[derive(Clone, Copy, Default, Deserialize)]
struct HitRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl HitRect {
    fn contains(&self, x: f64, y: f64) -> bool {
        self.w > 0.0 && x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

#[derive(Default)]
struct AppState {
    wake: Arc<Notify>,
    hit: Mutex<HitRect>,
    lyrics: Mutex<Option<Lyrics>>,
    metrics: Mutex<Option<island::Metrics>>,
}

#[tauri::command]
async fn control(action: String, state: State<'_, AppState>) -> Result<(), String> {
    spotify::control(&action).await?;
    // Spotify needs a moment before AppleScript reports the new track.
    tokio::time::sleep(Duration::from_millis(150)).await;
    state.wake.notify_one();
    Ok(())
}

#[tauri::command]
fn set_hit_rect(rect: HitRect, state: State<'_, AppState>) {
    *state.hit.lock().unwrap() = rect;
}

#[tauri::command]
fn get_lyrics(state: State<'_, AppState>) -> Option<Lyrics> {
    state.lyrics.lock().unwrap().clone()
}

#[tauri::command]
fn metrics(state: State<'_, AppState>) -> Option<island::Metrics> {
    *state.metrics.lock().unwrap()
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![control, set_hit_rect, get_lyrics, metrics])
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let window = app.get_webview_window("island").expect("island window");
            let m = island::setup(&window);
            let state = app.state::<AppState>();
            *state.metrics.lock().unwrap() = Some(m);
            let _ = app.emit("metrics", m);

            window.set_ignore_cursor_events(true)?;
            window.show()?;

            tauri::async_runtime::spawn(playback_loop(app.handle().clone(), state.wake.clone()));
            tauri::async_runtime::spawn(hover_loop(app.handle().clone(), window));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running astaroth");
}

async fn playback_loop(app: AppHandle, wake: Arc<Notify>) {
    let client = reqwest::Client::builder()
        .user_agent(concat!("astaroth/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .expect("http client");
    let cache: Arc<Mutex<HashMap<String, Lyrics>>> = Arc::default();
    let mut current = String::new();

    loop {
        match spotify::poll().await {
            Ok(pb) => {
                if let Playback::Active { track, .. } = &pb
                    && track.id != current
                {
                    current = track.id.clone();
                    tauri::async_runtime::spawn(load_lyrics(
                        app.clone(),
                        client.clone(),
                        cache.clone(),
                        track.clone(),
                    ));
                }
                let _ = app.emit("playback", &pb);
            }
            Err(e) => eprintln!("spotify: {e}"),
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
            _ = wake.notified() => {}
        }
    }
}

async fn load_lyrics(
    app: AppHandle,
    client: reqwest::Client,
    cache: Arc<Mutex<HashMap<String, Lyrics>>>,
    track: Track,
) {
    let cached = cache.lock().unwrap().get(&track.id).cloned();
    let lyr = match cached {
        Some(l) => l,
        None => match lyrics::fetch(&client, &track).await {
            Ok(l) => {
                cache.lock().unwrap().insert(track.id.clone(), l.clone());
                l
            }
            Err(e) => {
                eprintln!("lyrics: {e}");
                Lyrics::none(&track.id)
            }
        },
    };
    *app.state::<AppState>().lyrics.lock().unwrap() = Some(lyr.clone());
    let _ = app.emit("lyrics", &lyr);
}

// The window is larger than the island and ignores the mouse by default, so clicks on
// the transparent part reach the menu bar. Hover is detected here and the window only
// takes the mouse while the cursor is over the island itself.
async fn hover_loop(app: AppHandle, window: WebviewWindow) {
    let mut hovered = false;
    loop {
        tokio::time::sleep(Duration::from_millis(30)).await;
        let (Ok(cursor), Ok(origin), Ok(scale)) =
            (app.cursor_position(), window.outer_position(), window.scale_factor())
        else {
            continue;
        };
        let x = (cursor.x - origin.x as f64) / scale;
        let y = (cursor.y - origin.y as f64) / scale;
        let inside = app.state::<AppState>().hit.lock().unwrap().contains(x, y);
        if inside != hovered {
            hovered = inside;
            let _ = window.set_ignore_cursor_events(!inside);
            let _ = app.emit("hover", inside);
        }
    }
}
