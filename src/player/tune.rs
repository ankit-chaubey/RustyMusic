// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use super::Player;
use super::reason::Reason;
use crate::util::time::Jump;

impl Player {
    pub fn looping(&self, chat: i64, to: Option<bool>) -> Result<bool, Reason> {
        let mut map = self.chats.lock().unwrap();
        let slot = map
            .get_mut(&chat)
            .filter(|s| s.now.is_some())
            .ok_or(Reason::Idle)?;
        slot.looping = to.unwrap_or(!slot.looping);
        Ok(slot.looping)
    }

    pub(super) async fn elapsed(&self, chat: i64) -> Result<Duration, Reason> {
        let progress = self.calls.progress(chat).await?.elapsed;
        let base = self
            .chats
            .lock()
            .unwrap()
            .get(&chat)
            .map_or(Duration::ZERO, |s| s.base);
        Ok(progress + base)
    }

    pub async fn seek(&self, chat: i64, jump: Jump) -> Result<Duration, Reason> {
        let (length, live) = {
            let map = self.chats.lock().unwrap();
            let track = map
                .get(&chat)
                .and_then(|s| s.now.as_ref())
                .ok_or(Reason::Idle)?;
            (track.info.length, track.info.live)
        };
        if live {
            return Err(Reason::Live);
        }
        let elapsed = self.elapsed(chat).await?;
        let target = match jump {
            Jump::To(at) => at,
            Jump::By(secs) => Duration::from_secs(elapsed.as_secs().saturating_add_signed(secs)),
        };
        if length.is_some_and(|l| target >= l) {
            return Err(Reason::BadTime);
        }
        let plan = {
            let mut map = self.chats.lock().unwrap();
            let slot = map.get_mut(&chat).ok_or(Reason::Idle)?;
            let track = slot.now.as_ref().ok_or(Reason::Idle)?;
            let (plan, streamed) = (self.plan(track, target), track.stream.is_some());
            slot.started = Some(Instant::now());
            slot.base = if streamed { target } else { Duration::ZERO };
            plan
        };
        self.go(chat, plan).await?;
        Ok(target)
    }

    pub async fn volume(&self, chat: i64, user: Option<i64>, percent: u32) -> Result<(), Reason> {
        if percent > 200 {
            return Err(Reason::BadVolume);
        }
        let playing = self
            .chats
            .lock()
            .unwrap()
            .get(&chat)
            .is_some_and(|s| s.now.is_some());
        if !playing {
            return Err(Reason::Idle);
        }
        self.calls
            .set_volume(chat, user.unwrap_or(self.me), (percent * 100) as i32)
            .await?;
        Ok(())
    }
}
