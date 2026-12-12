// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;
use tgcalls::{AudioDescription, Format, MediaDescription, MediaSource};

use super::thumb::{self, Thumb};
use super::ytdlp::{AUDIO, base, exec};
use crate::config::Config;
use crate::player::track::{Stream, Track};

const PROBE: Duration = Duration::from_secs(10);
const LIMIT: Duration = Duration::from_secs(30);

pub struct Probe {
    pub page: String,
    pub url: String,
    pub title: String,
    pub length: Option<Duration>,
    pub copy: bool,
    pub live: bool,
    pub thumb: Option<String>,
}

#[derive(Deserialize)]
struct Row {
    title: Option<String>,
    duration: Option<f64>,
    webpage_url: Option<String>,
    url: Option<String>,
    acodec: Option<String>,
    is_live: Option<bool>,
    thumbnail: Option<String>,
    #[serde(default)]
    thumbnails: Vec<Thumb>,
}

pub async fn probe(cfg: &Config, query: &str) -> Result<Probe> {
    let target = match query.starts_with("http") {
        true => query.to_owned(),
        false => format!("ytsearch1:{query}"),
    };
    let mut cmd = base(&cfg.dl);
    cmd.args(["--no-playlist", "-j", "-f", AUDIO])
        .arg("--match-filter")
        .arg(format!("duration<=?{}", cfg.dl.max_len))
        .arg(&target);
    let out = exec(&cfg.dl, cmd, LIMIT).await?;
    let line = out
        .lines()
        .find(|l| l.starts_with('{'))
        .context("nothing found or too long")?;
    let row: Row = serde_json::from_str(line)?;
    let page = row
        .webpage_url
        .or_else(|| query.starts_with("http").then(|| query.to_owned()));
    let url = row.url.clone().unwrap_or_default();
    let copy = is_opus(cfg, row.acodec.as_deref(), &url).await;
    Ok(Probe {
        url,
        page: page.context("no page link for this result")?,
        title: row.title.unwrap_or_else(|| "unknown".into()),
        length: row
            .duration
            .filter(|d| *d > 0.0)
            .map(Duration::from_secs_f64),
        copy,
        live: row.is_live.unwrap_or(false),
        thumb: thumb::best(row.thumbnail, &row.thumbnails),
    })
}

async fn is_opus(cfg: &Config, acodec: Option<&str>, url: &str) -> bool {
    match acodec {
        Some("opus") => true,
        Some(other) if other != "none" => false,
        _ => codec_of(cfg, url).await.as_deref() == Some("opus"),
    }
}

async fn codec_of(cfg: &Config, url: &str) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    let mut cmd = tokio::process::Command::new(&cfg.bins.ffprobe);
    cmd.args(["-v", "error", "-select_streams", "a:0"])
        .args(["-show_entries", "stream=codec_name", "-of", "csv=p=0"])
        .arg(url)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    let out = tokio::time::timeout(PROBE, cmd.output()).await.ok()?.ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

impl Probe {
    pub fn into_track(self, by: String) -> Track {
        match self.live {
            true => {
                let mut track = Track::live(self.url, self.page, self.title, by);
                track.info.thumb = self.thumb;
                track
            }
            false => Track::streamed(self, by),
        }
    }
}

pub fn media(cfg: &Config, stream: &Stream, offset: Duration) -> MediaDescription {
    let q = cfg.quality.audio;
    let mut fetch = format!(
        "{} -q --no-warnings --no-playlist -f {} -o -",
        quote(&cfg.dl.bin),
        quote(AUDIO)
    );
    if let Some(cookies) = &cfg.dl.cookies {
        fetch += &format!(" --cookies {}", quote(&cookies.to_string_lossy()));
    }
    fetch += &format!(" {}", quote(&stream.page));
    let codec = if stream.copy {
        "-c:a copy"
    } else {
        "-c:a libopus -b:a 128k"
    };
    let seek = match offset.is_zero() {
        true => String::new(),
        false => format!("-ss {} ", offset.as_secs()),
    };
    let input = format!(
        "{fetch} | {} -loglevel error {seek}-i pipe:0 -vn {codec} -f ogg pipe:1",
        quote(&cfg.bins.ffmpeg)
    );
    MediaDescription {
        microphone: Some(AudioDescription {
            media_source: MediaSource::Shell,
            sample_rate: q.sample_rate,
            channel_count: q.channels,
            input,
            keep_open: false,
            bitrate: q.bitrate,
            format: Some(Format::Ogg),
            max_delay_ms: None,
        }),
        speaker: None,
        camera: None,
        screen: None,
    }
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::quote;

    #[test]
    fn quotes_single_quotes_safely() {
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), "'it'\\''s'");
        assert_eq!(quote("x; rm -rf /"), "'x; rm -rf /'");
    }
}
