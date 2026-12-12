// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::Result;

use super::{stream, ytdlp};
use crate::config::Config;
use crate::player::track::{Kind, Track};

pub async fn track(cfg: &Config, query: &str, kind: Kind, by: String) -> Result<Track> {
    if cfg.stream && kind == Kind::Audio {
        return Ok(stream::probe(cfg, query).await?.into_track(by));
    }
    let fetched = ytdlp::fetch(&cfg.dl, query, kind).await?;
    Ok(Track::new(fetched, kind, by))
}
