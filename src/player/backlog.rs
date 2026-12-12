// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Player;
use super::state::Entry;
use crate::media::get;
use crate::notify::text;

impl Player {
    pub fn add(&self, chat: i64, entries: Vec<Entry>) -> usize {
        let count = entries.len();
        self.chats
            .lock()
            .unwrap()
            .entry(chat)
            .or_default()
            .backlog
            .extend(entries);
        self.refill(chat);
        count
    }

    pub fn shuffle(&self, chat: i64) -> Option<usize> {
        let mut map = self.chats.lock().unwrap();
        let slot = map.get_mut(&chat).filter(|s| !s.backlog.is_empty())?;
        fastrand::shuffle(slot.backlog.make_contiguous());
        Some(slot.backlog.len())
    }

    pub fn refill(&self, chat: i64) {
        let player = self.clone();
        tokio::spawn(async move { player.pull(chat).await });
    }

    async fn pull(&self, chat: i64) {
        while self.hungry(chat) {
            let Some(ticket) = self.reserve(chat) else {
                break;
            };
            let (entry, auto) = match self.take(chat) {
                Some(entry) => (entry, false),
                None => match self.recommend(chat).await {
                    Some(entry) => (entry, true),
                    None => break,
                },
            };
            match get::track(&self.cfg, &entry.query, entry.kind, entry.by).await {
                Ok(track) => {
                    tracing::info!(chat, title = %track.info.title, auto, "queued song ready");
                    ticket.fill(track).await;
                }
                Err(e) => {
                    tracing::warn!(chat, "queued song failed: {e:#}");
                    if !auto {
                        let text = text::failed(self.words(chat), &e);
                        self.notify.say(chat, text).await;
                    }
                    if auto {
                        break;
                    }
                }
            }
        }
        if self.drained(chat) {
            self.finish(chat).await;
        }
    }

    fn take(&self, chat: i64) -> Option<Entry> {
        self.chats
            .lock()
            .unwrap()
            .get_mut(&chat)?
            .backlog
            .pop_front()
    }

    fn drained(&self, chat: i64) -> bool {
        let map = self.chats.lock().unwrap();
        map.get(&chat).is_some_and(|s| s.now.is_none() && !s.busy())
    }
}
