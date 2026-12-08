use std::time::Duration;

use super::Player;
use super::reason::Reason;
use super::track::Brief;
use crate::util::time::Jump;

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

    pub fn looping(&self, chat: i64, to: Option<bool>) -> Result<bool, Reason> {
        let mut map = self.chats.lock().unwrap();
        let slot = map
            .get_mut(&chat)
            .filter(|s| s.now.is_some())
            .ok_or(Reason::Idle)?;
        slot.looping = to.unwrap_or(!slot.looping);
        Ok(slot.looping)
    }

    pub async fn seek(&self, chat: i64, jump: Jump) -> Result<Duration, Reason> {
        let (source, length, live) = {
            let map = self.chats.lock().unwrap();
            let track = map
                .get(&chat)
                .and_then(|s| s.now.as_ref())
                .ok_or(Reason::Idle)?;
            (self.source(track), track.info.length, track.info.live)
        };
        if live {
            return Err(Reason::Live);
        }
        let elapsed = self.calls.progress(chat).await?.elapsed;
        let target = match jump {
            Jump::To(at) => at,
            Jump::By(secs) => Duration::from_secs(elapsed.as_secs().saturating_add_signed(secs)),
        };
        if length.is_some_and(|l| target >= l) {
            return Err(Reason::BadTime);
        }
        self.calls.seek(chat, source, target).await?;
        if let Some(slot) = self.chats.lock().unwrap().get_mut(&chat) {
            slot.started = Some(std::time::Instant::now());
        }
        Ok(target)
    }

    pub async fn volume(&self, chat: i64, user: Option<i64>, percent: u32) -> Result<(), Reason> {
        if percent > 200 {
            return Err(Reason::BadVolume);
        }
        self.check(chat, self.paused(chat))?;
        self.calls
            .set_volume(chat, user.unwrap_or(self.me), (percent * 100) as i32)
            .await?;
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
            looping,
            backlog,
            elapsed,
        })
    }

    fn paused(&self, chat: i64) -> bool {
        self.chats
            .lock()
            .unwrap()
            .get(&chat)
            .is_some_and(|s| s.paused)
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
