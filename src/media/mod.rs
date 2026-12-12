// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub mod flat;
pub mod get;
pub mod live;
pub mod local;
pub mod lyrics;
pub mod stream;
mod thumb;
pub mod youtube;
pub mod ytdlp;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tgcalls::{Media, StreamMode};

pub struct Fetched {
    pub path: PathBuf,
    pub title: String,
    pub length: Option<Duration>,
    pub link: Option<String>,
    pub thumb: Option<String>,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn uniq() -> String {
    let base = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("{base}{}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

pub async fn length(path: &Path) -> Option<Duration> {
    let info = Media::info(path.to_str()?, StreamMode::Capture)
        .await
        .ok()?;
    (info.duration_ms > 0).then(|| Duration::from_millis(info.duration_ms as u64))
}

pub fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten().filter(|e| e.path().is_file()) {
        let _ = std::fs::remove_file(entry.path());
    }
}
