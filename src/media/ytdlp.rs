// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use tokio::process::Command;
use tokio::time::timeout;

use super::thumb::{self, Thumb};
use super::{Fetched, length, uniq};
use crate::config::Dl;
use crate::player::track::Kind;

#[derive(Deserialize)]
struct Info {
    title: Option<String>,
    duration: Option<f64>,
    webpage_url: Option<String>,
    #[serde(default)]
    requested_downloads: Vec<Done>,
    #[serde(rename = "_filename")]
    name: Option<PathBuf>,
    thumbnail: Option<String>,
    #[serde(default)]
    thumbnails: Vec<Thumb>,
}

#[derive(Deserialize)]
struct Done {
    filepath: Option<PathBuf>,
}

pub(super) const AUDIO: &str = "ba[acodec=opus]/ba/b";

pub(super) fn base(dl: &Dl) -> Command {
    let mut cmd = Command::new(&dl.bin);
    cmd.args(["--no-warnings", "--quiet"]);
    if let Some(cookies) = &dl.cookies {
        cmd.arg("--cookies").arg(cookies);
    }
    cmd.stdin(Stdio::null()).kill_on_drop(true);
    cmd
}

pub(super) async fn exec(dl: &Dl, mut cmd: Command, limit: Duration) -> Result<String> {
    let out = timeout(limit, cmd.output())
        .await
        .map_err(|_| anyhow!("timed out after {}s", limit.as_secs()))?
        .with_context(|| format!("cannot run {}", dl.bin))?;
    if !out.status.success() {
        bail!("{}", last_line(&String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub async fn fetch(dl: &Dl, query: &str, kind: Kind) -> Result<Fetched> {
    let target = match query.starts_with("http") {
        true => query.to_owned(),
        false => format!("ytsearch1:{query}"),
    };
    let _slot = dl.slots.acquire().await?;
    let mut cmd = base(dl);
    cmd.args(["--no-playlist", "--no-simulate", "-j"])
        .args([
            "--concurrent-fragments",
            "4",
            "--merge-output-format",
            "mkv",
        ])
        .arg("--match-filter")
        .arg(format!("!is_live & duration<=?{}", dl.max_len))
        .arg("-f")
        .arg(format(kind, dl.height))
        .arg("-o")
        .arg(dl.dir.join(format!("%(id)s.{}.%(ext)s", uniq())))
        .arg(&target);
    let out = exec(dl, cmd, dl.timeout).await?;
    let line = out.lines().rev().find(|l| l.starts_with('{'));
    let Some(line) = line else {
        bail!("nothing downloaded, it may be live or too long")
    };
    let mut fetched = parse(line)?;
    if fetched.length.is_none() {
        fetched.length = length(&fetched.path).await;
    }
    Ok(fetched)
}

fn parse(line: &str) -> Result<Fetched> {
    let info: Info = serde_json::from_str(line)?;
    let path = info
        .requested_downloads
        .into_iter()
        .find_map(|d| d.filepath)
        .or(info.name)
        .context("yt-dlp reported no file")?;
    Ok(Fetched {
        path,
        title: info.title.unwrap_or_else(|| "unknown".into()),
        length: info
            .duration
            .filter(|d| *d > 0.0)
            .map(Duration::from_secs_f64),
        link: info.webpage_url,
        thumb: thumb::best(info.thumbnail, &info.thumbnails),
    })
}

fn format(kind: Kind, height: u32) -> String {
    match kind {
        Kind::Audio => AUDIO.into(),
        Kind::Video => format!(
            "bv[height<={height}][vcodec^=avc1]+ba[acodec=opus]/bv[height<={height}]+ba[acodec=opus]/bv[height<={height}]+ba/b[height<={height}]/b"
        ),
    }
}

fn last_line(text: &str) -> String {
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("yt-dlp failed");
    line.trim().trim_start_matches("ERROR: ").to_owned()
}
