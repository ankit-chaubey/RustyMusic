// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod alone;
mod auto;
mod backlog;
mod ctl;
mod events;
mod flow;
mod reason;
mod state;
mod ticket;
pub mod track;
mod tune;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ferogram::filters::Dispatcher;
use ferogram::update::Update;
use tgcalls::Calls;

use crate::config::Config;
use crate::notify::Notifier;
use crate::notify::lang::Words;
use crate::settings::Settings;

pub use ctl::{Skip, Status};
pub use reason::Reason;
pub use state::{Entry, LIMIT, Place};
pub use ticket::Ticket;

type Chats = Arc<Mutex<HashMap<i64, state::Slot>>>;

#[derive(Clone)]
pub struct Player {
    calls: Calls,
    chats: Chats,
    notify: Notifier,
    cfg: Arc<Config>,
    settings: Arc<Settings>,
    me: i64,
    router: Arc<Dispatcher>,
}

impl Player {
    pub fn new(
        client: ferogram::Client,
        notify: Notifier,
        cfg: Arc<Config>,
        settings: Arc<Settings>,
        me: i64,
    ) -> Self {
        let mut builder = Calls::builder(client)
            .audio(cfg.quality.audio)
            .video(cfg.quality.video)
            .ffmpeg(cfg.bins.ffmpeg.clone())
            .ffprobe(cfg.bins.ffprobe.clone());
        if let Some(limit) = cfg.max_chats {
            builder = builder.max_concurrent(limit);
        }
        let calls = builder.build();
        let mut router = Dispatcher::new();
        router.middleware(calls.clone());
        let player = Self {
            calls,
            chats: Chats::default(),
            notify,
            cfg,
            settings,
            me,
            router: Arc::new(router),
        };
        events::spawn(player.clone());
        player
    }

    pub async fn feed(&self, update: Update) {
        self.router.dispatch(update).await;
    }

    pub fn words(&self, chat: i64) -> &'static Words {
        self.settings.words(chat)
    }

    pub fn reserve(&self, chat: i64) -> Option<Ticket> {
        let mut map = self.chats.lock().unwrap();
        let slot = map.entry(chat).or_default();
        if slot.full() {
            return None;
        }
        slot.pending += 1;
        Some(Ticket::new(self.clone(), chat, false))
    }

    pub fn reserve_front(&self, chat: i64) -> Option<Ticket> {
        let mut map = self.chats.lock().unwrap();
        let slot = map.entry(chat).or_default();
        if slot.pending > 0 {
            return None;
        }
        slot.pending += 1;
        Some(Ticket::new(self.clone(), chat, true))
    }

    pub async fn active(&self) -> usize {
        self.calls.chats().await.len()
    }

    pub async fn shutdown(&self) {
        self.calls.shutdown().await;
        self.chats.lock().unwrap().clear();
    }
}
