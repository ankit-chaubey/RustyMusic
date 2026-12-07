use std::time::Duration;

use anyhow::{Result, bail};

use super::Player;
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
    pub elapsed: Duration,
}

impl Player {
    pub async fn skip(&self, chat: i64) -> Skip {
        let moved = {
            let mut map = self.chats.lock().unwrap();
            match map.get_mut(&chat) {
                Some(slot) if slot.now.is_some() => slot.advance(),
                _ => return Skip::Idle,
            }
        };
        match moved {
            true => {
                self.begin(chat).await;
                Skip::Next
            }
            false => {
                self.end(chat).await;
                Skip::Last
            }
        }
    }

    pub async fn stop(&self, chat: i64) -> bool {
        let known = self.chats.lock().unwrap().contains_key(&chat);
        self.end(chat).await;
        known
    }

    pub async fn pause(&self, chat: i64) -> Result<()> {
        self.check(chat, false)?;
        self.calls.pause(chat).await?;
        self.mark(chat, true);
        Ok(())
    }

    pub async fn resume(&self, chat: i64) -> Result<()> {
        self.check(chat, true)?;
        self.calls.resume(chat).await?;
        self.mark(chat, false);
        Ok(())
    }

    pub async fn status(&self, chat: i64) -> Option<Status> {
        let (now, next, paused) = {
            let map = self.chats.lock().unwrap();
            let slot = map.get(&chat)?;
            let now = slot.now.as_ref()?.info.clone();
            (now, slot.next.as_ref().map(|t| t.info.clone()), slot.paused)
        };
        let elapsed = self
            .calls
            .progress(chat)
            .await
            .map(|p| p.elapsed)
            .unwrap_or_default();
        Some(Status {
            now,
            next,
            paused,
            elapsed,
        })
    }

    fn check(&self, chat: i64, paused: bool) -> Result<()> {
        let map = self.chats.lock().unwrap();
        let Some(slot) = map.get(&chat).filter(|s| s.now.is_some()) else {
            bail!("nothing is playing")
        };
        match (slot.paused, paused) {
            (true, false) => bail!("already paused"),
            (false, true) => bail!("not paused"),
            _ => Ok(()),
        }
    }

    fn mark(&self, chat: i64, paused: bool) {
        if let Some(slot) = self.chats.lock().unwrap().get_mut(&chat) {
            slot.paused = paused;
        }
    }
}
