// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use serde::Deserialize;

use super::ytdlp::{base, exec};
use crate::config::Dl;

const LIMIT: Duration = Duration::from_secs(30);

pub struct Live {
    pub url: String,
    pub title: String,
}

#[derive(Deserialize)]
struct Row {
    url: Option<String>,
    title: Option<String>,
}

pub async fn resolve(dl: &Dl, link: &str) -> Live {
    let mut cmd = base(dl);
    cmd.args(["--no-playlist", "-j", "-f", "ba/b"]).arg(link);
    let row = exec(dl, cmd, LIMIT).await.ok().and_then(|out| parse(&out));
    Live {
        url: row
            .as_ref()
            .and_then(|r| r.url.clone())
            .unwrap_or_else(|| link.to_owned()),
        title: row.and_then(|r| r.title).unwrap_or_else(|| host(link)),
    }
}

fn parse(out: &str) -> Option<Row> {
    let line = out.lines().find(|l| l.starts_with('{'))?;
    serde_json::from_str(line).ok()
}

fn host(link: &str) -> String {
    let rest = link.split("//").nth(1).unwrap_or(link);
    rest.split('/').next().unwrap_or(rest).to_owned()
}
