// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod env;
mod quality;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::sync::Semaphore;

pub use quality::Quality;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    User,
    Dual,
}

pub struct Login {
    pub session: PathBuf,
    pub string: Option<String>,
}

pub struct BotLogin {
    pub token: String,
    pub session: PathBuf,
}

pub struct Dl {
    pub bin: String,
    pub cookies: Option<PathBuf>,
    pub dir: PathBuf,
    pub max_len: u64,
    pub timeout: Duration,
    pub height: u32,
    pub playlist_max: usize,
    pub slots: Arc<Semaphore>,
}

pub struct Bins {
    pub ffmpeg: String,
    pub ffprobe: String,
}

pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub mode: Mode,
    pub user: Login,
    pub bot: Option<BotLogin>,
    pub sudo: Vec<i64>,
    pub public: bool,
    pub prefixes: Vec<char>,
    pub dl: Dl,
    pub quality: Quality,
    pub bins: Bins,
    pub log: String,
    pub settings: PathBuf,
    pub lyrics: String,
    pub alone: Duration,
    pub stream: bool,
    pub max_chats: Option<usize>,
    pub clean_delay: Duration,
    pub locales: PathBuf,
}

impl Config {
    pub fn load() -> Result<Self> {
        let mode = match env::flag("BOT_MODE", false) {
            true => Mode::Dual,
            false => Mode::User,
        };
        let bot = match mode {
            Mode::Dual => Some(BotLogin {
                token: env::need("BOT_TOKEN")?,
                session: env::path("BOT_SESSION", "bot.session"),
            }),
            Mode::User => None,
        };
        let prefixes = env::get("PREFIXES")
            .map(|p| p.chars().filter(|c| !c.is_whitespace()).collect())
            .unwrap_or_else(|| default_prefixes(mode));
        let quality = Quality::load();
        Ok(Self {
            api_id: env::need("API_ID")?
                .parse()
                .context("API_ID must be a number")?,
            api_hash: env::need("API_HASH")?,
            mode,
            user: Login {
                session: env::path("SESSION", "user.session"),
                string: env::get("SESSION_STRING"),
            },
            bot,
            sudo: env::ids("SUDO_IDS"),
            public: env::flag("PUBLIC", false),
            prefixes,
            dl: Dl {
                bin: env::get("YTDLP_BIN").unwrap_or_else(|| "yt-dlp".into()),
                cookies: env::get("YTDLP_COOKIES").map(PathBuf::from),
                dir: env::path("DOWNLOAD_DIR", "downloads"),
                max_len: env::parse("MAX_DURATION", 10_800),
                timeout: Duration::from_secs(env::parse("DOWNLOAD_TIMEOUT", 300)),
                height: quality.height,
                playlist_max: env::parse("PLAYLIST_MAX", 50),
                slots: Arc::new(Semaphore::new(env::parse("MAX_DOWNLOADS", 3usize).max(1))),
            },
            quality,
            bins: Bins {
                ffmpeg: env::get("FFMPEG_BIN").unwrap_or_else(|| "ffmpeg".into()),
                ffprobe: env::get("FFPROBE_BIN").unwrap_or_else(|| "ffprobe".into()),
            },
            log: env::get("LOG_LEVEL").unwrap_or_else(|| "info".into()),
            settings: env::path("SETTINGS_FILE", "settings.json"),
            lyrics: env::get("LYRICS_URL")
                .unwrap_or_else(|| "https://lrclib.net/api/search".into()),
            alone: Duration::from_secs(env::parse("ALONE_SECS", 60)),
            stream: env::flag("STREAM", false),
            max_chats: Some(env::parse("MAX_CHATS", 0usize)).filter(|n| *n > 0),
            clean_delay: Duration::from_secs(env::parse("CLEAN_DELAY", 900)),
            locales: env::path("LOCALES_DIR", "locales"),
        })
    }
}

fn default_prefixes(mode: Mode) -> Vec<char> {
    match mode {
        Mode::User => vec!['.'],
        Mode::Dual => vec!['/'],
    }
}
