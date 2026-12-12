// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use anyhow::Result;
use serde::Deserialize;

pub struct Lyrics {
    pub title: String,
    pub artist: String,
    pub text: String,
}

#[derive(Deserialize)]
struct Row {
    #[serde(rename = "trackName")]
    track: Option<String>,
    #[serde(rename = "artistName")]
    artist: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain: Option<String>,
}

pub async fn find(base: &str, query: &str) -> Result<Option<Lyrics>> {
    let (base, query) = (base.to_owned(), tidy(query));
    tokio::task::spawn_blocking(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into();
        let mut resp = agent.get(&base).query("q", &query).call()?;
        let rows: Vec<Row> = resp.body_mut().read_json()?;
        Ok(rows.into_iter().find_map(|r| {
            let text = r.plain.filter(|t| !t.trim().is_empty())?;
            Some(Lyrics {
                title: r.track.unwrap_or_default(),
                artist: r.artist.unwrap_or_default(),
                text,
            })
        }))
    })
    .await?
}

fn tidy(title: &str) -> String {
    let mut depth = 0u32;
    let kept: String = title
        .chars()
        .filter(|&c| match c {
            '(' | '[' => {
                depth += 1;
                false
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn drops_bracketed_noise() {
        assert_eq!(
            tidy("Song Name (Official Video) [4K]  - Artist"),
            "Song Name - Artist"
        );
        assert_eq!(tidy("plain"), "plain");
    }
}
