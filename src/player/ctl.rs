// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use super::Player;
use super::reason::Reason;
use super::track::Brief;

pub enum Skip {
    Next,
    Last,
    Idle,
}

pub struct Status {
    pub now: Brief,
    pub next: Option<Brief>,
    pub paused: bool,
    pub looping: bool,
    pub backlog: usize,
    pub elapsed: Duration,
}

impl Player {
    pub async fn skip(&self, chat: i64) -> Skip {
        let (moved, busy) = {
            let mut map = self.chats.lock().unwrap();
            match map.get_mut(&chat) {
                Some(slot) if slot.now.is_some() => (slot.advance(), slot.busy()),
                _ => return Skip::Idle,
            }
        };
        if moved {
            self.begin(chat).await;
            self.refill(chat);
            Skip::Next
        } else if busy {
            self.refill(chat);
            Skip::Next
        } else {
            self.end(chat).await;
            Skip::Last
        }
    }

    pub async fn stop(&self, chat: i64) -> bool {
        let known = self.chats.lock().unwrap().contains_key(&chat);
        self.end(chat).await;
        known
    }

    pub fn remove(&self, chat: i64) -> Result<Brief, Reason> {
        let removed = self
            .chats
            .lock()
            .unwrap()
            .get_mut(&chat)
            .and_then(|s| s.next.take());
        let brief = removed.map(|t| t.info.clone()).ok_or(Reason::Empty)?;
        self.refill(chat);
        Ok(brief)
    }

    pub async fn pause(&self, chat: i64) -> Result<(), Reason> {
        self.check(chat, false)?;
        self.calls.pause(chat).await?;
        self.mark(chat, true);
        Ok(())
    }

    pub async fn resume(&self, chat: i64) -> Result<(), Reason> {
        self.check(chat, true)?;
        self.calls.resume(chat).await?;
        self.mark(chat, false);
        Ok(())
    }

    pub async fn status(&self, chat: i64) -> Option<Status> {
        let (now, next, paused, looping, backlog) = {
            let map = self.chats.lock().unwrap();
            let slot = map.get(&chat)?;
            let now = slot.now.as_ref()?.info.clone();
            let next = slot.next.as_ref().map(|t| t.info.clone());
            (now, next, slot.paused, slot.looping, slot.backlog.len())
        };
        let elapsed = self.elapsed(chat).await.unwrap_or_default();
        Some(Status {
            now,
            next,
            paused,
            looping,
            backlog,
            elapsed,
        })
    }

    fn check(&self, chat: i64, paused: bool) -> Result<(), Reason> {
        let map = self.chats.lock().unwrap();
        let slot = map
            .get(&chat)
            .filter(|s| s.now.is_some())
            .ok_or(Reason::Idle)?;
        match (slot.paused, paused) {
            (true, false) => Err(Reason::AlreadyPaused),
            (false, true) => Err(Reason::NotPaused),
            _ => Ok(()),
        }
    }

    fn mark(&self, chat: i64, paused: bool) {
        if let Some(slot) = self.chats.lock().unwrap().get_mut(&chat) {
            slot.paused = paused;
        }
    }
}
