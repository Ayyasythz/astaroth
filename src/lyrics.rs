use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};

use crate::spotify::Track;

const API: &str = "https://lrclib.net/api";

#[derive(Clone, Serialize)]
pub struct Line {
    pub t: f64,
    pub text: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Synced,
    Plain,
    Instrumental,
    Missing,
}

#[derive(Clone, Serialize)]
pub struct Lyrics {
    pub track_id: String,
    pub kind: Kind,
    pub lines: Vec<Line>,
}

impl Lyrics {
    pub fn none(track_id: &str) -> Self {
        Self { track_id: track_id.to_string(), kind: Kind::Missing, lines: vec![] }
    }
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "syncedLyrics")]
    synced: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain: Option<String>,
    instrumental: Option<bool>,
    duration: Option<f64>,
}

fn err(e: reqwest::Error) -> String {
    e.to_string()
}

pub async fn fetch(client: &Client, track: &Track) -> Result<Lyrics, String> {
    let duration = track.duration_ms as f64 / 1000.0;
    let duration_s = format!("{duration:.0}");
    let res = client
        .get(format!("{API}/get"))
        .query(&[
            ("track_name", track.name.as_str()),
            ("artist_name", track.artist.as_str()),
            ("album_name", track.album.as_str()),
            ("duration", duration_s.as_str()),
        ])
        .send()
        .await
        .map_err(err)?;

    let item = match res.status() {
        s if s.is_success() => Some(res.json::<Item>().await.map_err(err)?),
        StatusCode::NOT_FOUND => search(client, track, duration).await?,
        s => return Err(format!("lrclib: {s}")),
    };
    Ok(item.map_or_else(|| Lyrics::none(&track.id), |i| from_item(&track.id, i)))
}

async fn search(client: &Client, track: &Track, duration: f64) -> Result<Option<Item>, String> {
    // Spotify titles carry suffixes like " - Remastered 2011" that LRCLIB does not.
    let name = track.name.split(" - ").next().unwrap_or(&track.name).trim();
    let artist = track.artist.split(',').next().unwrap_or("").trim();
    let mut items: Vec<Item> = client
        .get(format!("{API}/search"))
        .query(&[("track_name", name), ("artist_name", artist)])
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?
        .json()
        .await
        .map_err(err)?;

    let close = |i: &Item| i.duration.is_some_and(|d| (d - duration).abs() < 4.0);
    let pick = items
        .iter()
        .position(|i| i.synced.is_some() && close(i))
        .or_else(|| items.iter().position(|i| i.synced.is_some()))
        .or_else(|| items.iter().position(|i| i.plain.is_some()));
    Ok(pick.map(|i| items.swap_remove(i)))
}

fn from_item(track_id: &str, item: Item) -> Lyrics {
    let make = |kind, lines| Lyrics { track_id: track_id.to_string(), kind, lines };
    if item.instrumental.unwrap_or(false) {
        return make(Kind::Instrumental, vec![]);
    }
    if let Some(src) = item.synced.as_deref() {
        let lines = parse_lrc(src);
        if !lines.is_empty() {
            return make(Kind::Synced, lines);
        }
    }
    if let Some(src) = item.plain.as_deref().filter(|s| !s.trim().is_empty()) {
        let lines = src.lines().map(|l| Line { t: 0.0, text: l.trim().to_string() }).collect();
        return make(Kind::Plain, lines);
    }
    Lyrics::none(track_id)
}

pub fn parse_lrc(src: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    for raw in src.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(inner) = rest.strip_prefix('[') {
            let Some(end) = inner.find(']') else { break };
            let Some(t) = parse_stamp(&inner[..end]) else { break };
            stamps.push(t);
            rest = &inner[end + 1..];
        }
        let text = rest.trim();
        lines.extend(stamps.into_iter().map(|t| Line { t, text: text.to_string() }));
    }
    lines.sort_by(|a, b| a.t.total_cmp(&b.t));
    lines
}

fn parse_stamp(s: &str) -> Option<f64> {
    let (m, sec) = s.split_once(':')?;
    let m: f64 = m.trim().parse().ok()?;
    let sec: f64 = sec.trim().parse().ok()?;
    Some((m * 60.0 + sec) * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc() {
        let lines = parse_lrc("[ar:Someone]\n[00:12.50]Halo\n[01:02.00][00:05.00]Lagi\n[00:20.00]\n");
        let got: Vec<(f64, &str)> = lines.iter().map(|l| (l.t, l.text.as_str())).collect();
        assert_eq!(got, vec![(5000.0, "Lagi"), (12500.0, "Halo"), (20000.0, ""), (62000.0, "Lagi")]);
    }
}
