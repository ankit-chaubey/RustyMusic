// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::path::Path;

use anyhow::{Result, anyhow};
use ferogram::media::Document;
use ferogram::update::IncomingMessage;
use tokio::fs::File;

use super::{Fetched, length, uniq};
use crate::player::track::Kind;

const AUDIO: [&str; 9] = [
    "mp3", "m4a", "ogg", "oga", "opus", "flac", "wav", "aac", "wma",
];
const VIDEO: [&str; 6] = ["mp4", "mkv", "webm", "mov", "avi", "ts"];

pub fn kind(doc: &Document) -> Option<Kind> {
    let mime = doc.mime_type();
    if mime.starts_with("audio/") {
        return Some(Kind::Audio);
    }
    if mime.starts_with("video/") {
        return Some(Kind::Video);
    }
    let ext = doc.file_name()?.rsplit('.').next()?.to_ascii_lowercase();
    match ext.as_str() {
        e if AUDIO.contains(&e) => Some(Kind::Audio),
        e if VIDEO.contains(&e) => Some(Kind::Video),
        _ => None,
    }
}

pub async fn save(msg: &IncomingMessage, doc: &Document, dir: &Path) -> Result<Fetched> {
    let name = doc.file_name().unwrap_or("telegram_file");
    let path = dir.join(format!("{}_{}", uniq(), clean(name)));
    let mut file = File::create(&path).await?;
    let saved = msg.download(&mut file).await;
    drop(file);
    if let Err(e) = saved {
        let _ = tokio::fs::remove_file(&path).await;
        return Err(anyhow!("download failed: {e}"));
    }
    let title = Path::new(name)
        .file_stem()
        .map_or_else(|| name.to_owned(), |s| s.to_string_lossy().into_owned());
    Ok(Fetched {
        length: length(&path).await,
        path,
        title,
        link: None,
        thumb: None,
    })
}

fn clean(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}
