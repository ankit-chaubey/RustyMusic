// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use ferogram::tl::enums::{Peer, ReplyMarkup};
use ferogram::update::IncomingMessage;
use ferogram::{Client, InputMessage};

use super::Ctx;
use crate::clean::Cleaner;
use crate::util::ids;
use crate::util::mark::mark;

#[derive(Clone)]
pub struct Say {
    client: Client,
    clean: Arc<Cleaner>,
    chat: Option<i64>,
    peer: Peer,
    to: i32,
}

impl Say {
    pub fn new(ctx: &Ctx, msg: &IncomingMessage) -> Option<Self> {
        Some(Self::at(ctx, msg.peer_id()?.clone(), msg.id()))
    }

    pub fn at(ctx: &Ctx, peer: Peer, to: i32) -> Self {
        Self {
            client: ctx.client.clone(),
            clean: ctx.clean.clone(),
            chat: ids::channel(&peer),
            peer,
            to,
        }
    }

    pub async fn send(&self, html: impl AsRef<str>) -> Option<IncomingMessage> {
        self.deliver(InputMessage::html(mark(html))).await
    }

    pub async fn keyboard(
        &self,
        html: impl AsRef<str>,
        markup: ReplyMarkup,
    ) -> Option<IncomingMessage> {
        self.deliver(InputMessage::html(mark(html)).reply_markup(markup))
            .await
    }

    async fn deliver(&self, msg: InputMessage) -> Option<IncomingMessage> {
        let msg = msg.reply_to(Some(self.to)).no_webpage(true);
        match self.client.send_message(self.peer.clone(), msg).await {
            Ok(sent) => {
                if let Some(chat) = self.chat {
                    self.clean.track(chat, sent.id());
                }
                Some(sent)
            }
            Err(e) => {
                tracing::warn!("reply failed: {e}");
                None
            }
        }
    }

    pub async fn text(&self, html: impl AsRef<str>) {
        self.send(html).await;
    }

    pub async fn edit(&self, at: Option<IncomingMessage>, html: impl AsRef<str>) {
        let Some(at) = at else {
            return self.text(html).await;
        };
        let msg = InputMessage::html(mark(html)).no_webpage(true);
        if let Err(e) = self
            .client
            .edit_message(self.peer.clone(), at.id(), msg)
            .await
        {
            tracing::warn!("edit failed: {e}");
        }
    }

    pub async fn wipe(&self, at: Option<IncomingMessage>) {
        if let Some(at) = at {
            let _ = at.delete_with(&self.client).await;
        }
    }
}
