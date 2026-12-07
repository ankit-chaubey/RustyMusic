mod ctl;
mod events;
mod flow;
mod state;
mod ticket;
pub mod track;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tgcalls::Calls;

use crate::config::{Bins, Quality};
use crate::notify::Notifier;

pub use ctl::{Skip, Status};
pub use state::{LIMIT, Place};
pub use ticket::Ticket;

type Chats = Arc<Mutex<HashMap<i64, state::Slot>>>;

#[derive(Clone)]
pub struct Player {
    calls: Calls,
    chats: Chats,
    notify: Notifier,
    quality: Quality,
}

impl Player {
    pub fn new(client: ferogram::Client, notify: Notifier, quality: Quality, bins: &Bins) -> Self {
        let calls = Calls::builder(client)
            .audio(quality.audio)
            .video(quality.video)
            .ffmpeg(bins.ffmpeg.clone())
            .ffprobe(bins.ffprobe.clone())
            .build();
        let player = Self {
            calls,
            chats: Chats::default(),
            notify,
            quality,
        };
        events::spawn(player.clone());
        player
    }

    pub fn reserve(&self, chat: i64) -> Option<Ticket> {
        let mut map = self.chats.lock().unwrap();
        let slot = map.entry(chat).or_default();
        if slot.full() {
            return None;
        }
        slot.pending += 1;
        Some(Ticket::new(self.clone(), chat))
    }

    pub async fn shutdown(&self) {
        self.calls.shutdown().await;
        self.chats.lock().unwrap().clear();
    }
}
