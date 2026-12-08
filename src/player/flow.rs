use std::time::Instant;

use anyhow::Result;
use tgcalls::{Media, Source};

use super::Player;
use super::track::{Kind, Track};
use crate::notify::text;

impl Player {
    pub(super) fn source(&self, track: &Track) -> Source {
        let q = self.cfg.quality;
        let source = Media::file(track.src.clone()).audio(q.audio);
        match track.info.kind {
            Kind::Audio => source.audio_only(),
            Kind::Video => source.video(q.video),
        }
    }

    async fn start(&self, chat: i64, announce: bool) -> Result<()> {
        let (source, brief) = {
            let mut map = self.chats.lock().unwrap();
            let Some(slot) = map.get_mut(&chat) else {
                return Ok(());
            };
            let Some(track) = slot.now.as_ref() else {
                return Ok(());
            };
            let out = (self.source(track), track.info.clone());
            slot.started = Some(Instant::now());
            slot.paused = false;
            out
        };
        self.calls.play(chat, source).await?;
        tracing::info!(chat, title = %brief.title, kind = ?brief.kind, live = brief.live, "playing");
        if announce {
            self.notify
                .say(chat, text::playing(self.words(chat), &brief))
                .await;
        }
        self.lonely(chat);
        Ok(())
    }

    pub(super) async fn begin(&self, chat: i64) {
        self.run(chat, true).await;
    }

    pub(super) async fn replay(&self, chat: i64) {
        self.run(chat, false).await;
    }

    async fn run(&self, chat: i64, mut announce: bool) {
        loop {
            let Err(e) = self.start(chat, announce).await else {
                return;
            };
            tracing::warn!(chat, "start failed: {e:#}");
            self.notify
                .say(chat, text::failed(self.words(chat), &e))
                .await;
            announce = true;
            if !self.advance(chat) {
                self.finish(chat).await;
                return;
            }
        }
    }

    pub(super) fn advance(&self, chat: i64) -> bool {
        let mut map = self.chats.lock().unwrap();
        map.get_mut(&chat).is_some_and(|slot| slot.advance())
    }

    pub(super) async fn end(&self, chat: i64) {
        self.chats.lock().unwrap().remove(&chat);
        if let Err(e) = self.calls.leave(chat).await {
            tracing::debug!(chat, "leave: {e}");
        }
    }

    pub(super) async fn finish(&self, chat: i64) {
        self.end(chat).await;
        tracing::info!(chat, "queue empty, left call");
        self.notify
            .say(chat, self.words(chat).done.to_owned())
            .await;
    }
}
