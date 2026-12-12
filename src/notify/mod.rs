// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub mod lang;
pub mod text;

use std::sync::Arc;

use ferogram::{Client, InputMessage, tl};

use crate::clean::Cleaner;
use crate::util::mark::mark;

#[derive(Clone)]
pub struct Notifier {
    client: Client,
    clean: Arc<Cleaner>,
    photos: bool,
}

impl Notifier {
    pub fn new(client: Client, clean: Arc<Cleaner>, photos: bool) -> Self {
        Self {
            client,
            clean,
            photos,
        }
    }

    pub async fn say(&self, chat: i64, html: String) {
        let msg = InputMessage::html(mark(html)).no_webpage(true);
        if let Some(id) = self.send(chat, msg).await {
            self.clean.track(chat, id);
        }
    }

    pub async fn card(&self, chat: i64, html: String, thumb: Option<&str>) {
        let photo = thumb
            .filter(|_| self.photos)
            .map(|url| InputMessage::html(mark(&html)).copy_media(external(url)));
        let mut sent = None;
        if let Some(msg) = photo {
            sent = self.send(chat, msg).await;
        }
        if sent.is_none() {
            sent = self
                .send(chat, InputMessage::html(mark(&html)).no_webpage(true))
                .await;
        }
        if let Some(id) = sent {
            self.clean.hold(chat, id);
        }
    }

    pub fn release(&self, chat: i64) {
        self.clean.release(chat);
    }

    async fn send(&self, chat: i64, msg: InputMessage) -> Option<i32> {
        match self.client.send_message(chat, msg).await {
            Ok(sent) => Some(sent.id()),
            Err(e) => {
                tracing::warn!(chat, "notify failed: {e}");
                None
            }
        }
    }
}

fn external(url: &str) -> tl::enums::InputMedia {
    tl::enums::InputMedia::PhotoExternal(tl::types::InputMediaPhotoExternal {
        spoiler: false,
        url: url.to_owned(),
        ttl_seconds: None,
    })
}
