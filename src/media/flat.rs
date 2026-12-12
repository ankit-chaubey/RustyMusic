// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use anyhow::Result;
use serde::Deserialize;

use super::ytdlp::{base, exec};
use crate::config::Dl;

const RELATED: usize = 20;
const LIMIT: Duration = Duration::from_secs(60);

pub struct Hit {
    pub title: String,
    pub url: String,
    pub length: Option<Duration>,
}

#[derive(Deserialize)]
struct Row {
    title: Option<String>,
    url: Option<String>,
    webpage_url: Option<String>,
    duration: Option<f64>,
}

pub async fn search(dl: &Dl, query: &str, count: usize) -> Result<Vec<Hit>> {
    run(dl, &format!("ytsearch{count}:{query}"), count).await
}

pub async fn related(dl: &Dl, id: &str) -> Result<Vec<Hit>> {
    run(dl, &super::youtube::mix_url(id), RELATED).await
}

pub async fn list(dl: &Dl, url: &str) -> Result<Vec<Hit>> {
    run(dl, url, dl.playlist_max).await
}

async fn run(dl: &Dl, target: &str, end: usize) -> Result<Vec<Hit>> {
    let mut cmd = base(dl);
    cmd.args(["--flat-playlist", "-j", "--playlist-end"])
        .arg(end.to_string())
        .arg(target);
    let out = exec(dl, cmd, LIMIT).await?;
    Ok(out.lines().filter_map(hit).collect())
}

fn hit(line: &str) -> Option<Hit> {
    let row: Row = serde_json::from_str(line).ok()?;
    let url = row
        .url
        .or(row.webpage_url)
        .filter(|u| u.starts_with("http"))?;
    Some(Hit {
        title: row.title.unwrap_or_else(|| url.clone()),
        length: row
            .duration
            .filter(|d| *d > 0.0)
            .map(Duration::from_secs_f64),
        url,
    })
}
