// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use anyhow::Result;
use tgcalls::{Media, MediaDescription, Source, TgCallsError};

use super::Player;
use super::track::{Kind, Track};
use crate::media::{stream, youtube};
use crate::notify::text;

pub(super) enum Plan {
    Play(Source),
    Seek(Source, Duration),
    Raw(MediaDescription),
}

impl Player {
    fn source(&self, track: &Track) -> Source {
        let q = self.cfg.quality;
        let source = Media::file(track.src.clone()).audio(q.audio);
        match track.info.kind {
            Kind::Audio => source.audio_only(),
            Kind::Video => source.video(q.video),
        }
    }

    pub(super) fn plan(&self, track: &Track, offset: Duration) -> Plan {
        match (&track.stream, offset.is_zero()) {
            (Some(spec), _) => Plan::Raw(stream::media(&self.cfg, spec, offset)),
            (None, true) => Plan::Play(self.source(track)),
            (None, false) => Plan::Seek(self.source(track), offset),
        }
    }

    pub(super) async fn go(&self, chat: i64, plan: Plan) -> Result<(), TgCallsError> {
        match plan {
            Plan::Play(source) => self.calls.play(chat, source).await,
            Plan::Seek(source, at) => self.calls.seek(chat, source, at).await,
            Plan::Raw(media) => self.calls.play_media(chat, media).await,
        }
    }

    async fn start(&self, chat: i64, announce: bool) -> Result<()> {
        let (plan, brief) = {
            let mut map = self.chats.lock().unwrap();
            let Some(slot) = map.get_mut(&chat) else {
                return Ok(());
            };
            let Some(track) = slot.now.as_ref() else {
                return Ok(());
            };
            let id = track.info.link.as_deref().and_then(youtube::video_id);
            let out = (self.plan(track, Duration::ZERO), track.info.clone());
            if let Some(id) = id {
                slot.remember(id);
            }
            slot.started = Some(Instant::now());
            slot.base = Duration::ZERO;
            slot.paused = false;
            out
        };
        self.go(chat, plan).await?;
        tracing::info!(chat, title = %brief.title, kind = ?brief.kind, live = brief.live, "playing");
        if announce {
            let caption = text::playing(self.words(chat), &brief);
            self.notify
                .card(chat, caption, brief.thumb.as_deref())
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
        self.notify.release(chat);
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
