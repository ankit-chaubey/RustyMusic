// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::VecDeque;

use super::Player;
use super::state::Entry;
use crate::media::flat::{self, Hit};
use crate::media::youtube;

const CANDIDATES: usize = 10;
pub const AUTO: &str = "autoplay";

impl Player {
    pub(super) async fn recommend(&self, chat: i64) -> Option<Entry> {
        if !self.settings.get(chat).autoplay {
            return None;
        }
        let (link, kind, played) = {
            let map = self.chats.lock().unwrap();
            let slot = map.get(&chat)?;
            let now = slot.now.as_ref().filter(|t| !t.info.live)?;
            (now.info.link.clone()?, now.info.kind, slot.played.clone())
        };
        let id = youtube::video_id(&link)?;
        let hits = flat::related(&self.cfg.dl, &id)
            .await
            .inspect_err(|e| tracing::warn!(chat, "autoplay lookup failed: {e:#}"))
            .ok()?;
        let query = choose(&hits, &played, &id)?;
        tracing::info!(chat, %query, "autoplay pick");
        Some(Entry {
            query,
            kind,
            by: AUTO.into(),
        })
    }

    pub(super) fn hungry(&self, chat: i64) -> bool {
        let auto = self.settings.get(chat).autoplay;
        let map = self.chats.lock().unwrap();
        map.get(&chat)
            .is_some_and(|s| !s.backlog.is_empty() || (auto && s.now.is_some()))
    }
}

pub(super) fn choose(hits: &[Hit], played: &VecDeque<String>, current: &str) -> Option<String> {
    let fresh: Vec<&Hit> = hits
        .iter()
        .filter(|h| {
            youtube::video_id(&h.url).is_some_and(|id| id != current && !played.contains(&id))
        })
        .take(CANDIDATES)
        .collect();
    (!fresh.is_empty()).then(|| fresh[fastrand::usize(..fresh.len())].url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: &str) -> Hit {
        Hit {
            title: id.into(),
            url: format!("https://www.youtube.com/watch?v={id}"),
            length: None,
        }
    }

    #[test]
    fn skips_current_and_already_played() {
        let hits = [hit("aaaaaaaaaaa"), hit("bbbbbbbbbbb"), hit("ccccccccccc")];
        let played: VecDeque<String> = ["bbbbbbbbbbb".to_owned()].into();
        for _ in 0..20 {
            let url = choose(&hits, &played, "aaaaaaaaaaa").unwrap();
            assert!(url.ends_with("ccccccccccc"));
        }
    }

    #[test]
    fn gives_nothing_when_all_are_used() {
        let hits = [hit("aaaaaaaaaaa")];
        assert!(choose(&hits, &VecDeque::new(), "aaaaaaaaaaa").is_none());
        assert!(choose(&[], &VecDeque::new(), "x").is_none());
    }
}
