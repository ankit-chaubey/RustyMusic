use std::time::Instant;

use anyhow::Result;
use tgcalls::{Media, Source};

use super::Player;
use super::state::Slot;
use super::track::{Kind, Track};
use crate::notify::text;

impl Player {
    fn source(&self, track: &Track) -> Source {
        let source =
            Media::file(track.path.to_string_lossy().into_owned()).audio(self.quality.audio);
        match track.info.kind {
            Kind::Audio => source.audio_only(),
            Kind::Video => source.video(self.quality.video),
        }
    }

    async fn start(&self, chat: i64) -> Result<()> {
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
        tracing::info!(chat, title = %brief.title, kind = ?brief.kind, "playing");
        self.notify.say(chat, text::playing(&brief)).await;
        Ok(())
    }

    pub(super) async fn begin(&self, chat: i64) {
        loop {
            let Err(e) = self.start(chat).await else {
                return;
            };
            tracing::warn!(chat, "start failed: {e:#}");
            self.notify.say(chat, text::failed(&e)).await;
            if !self.advance(chat) {
                self.finish(chat).await;
                return;
            }
        }
    }

    pub(super) fn advance(&self, chat: i64) -> bool {
        self.chats
            .lock()
            .unwrap()
            .get_mut(&chat)
            .is_some_and(Slot::advance)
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
        self.notify.say(chat, text::done()).await;
    }
}
