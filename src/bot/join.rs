// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};
use ferogram::tl::enums::ExportedChatInvite;

use super::Ctx;
use crate::config::Mode;

const INVITE_SECS: u64 = 300;

#[derive(Default)]
pub struct Joined {
    chats: Mutex<HashSet<i64>>,
}

impl Joined {
    fn has(&self, chat: i64) -> bool {
        self.chats.lock().unwrap().contains(&chat)
    }

    fn add(&self, chat: i64) {
        self.chats.lock().unwrap().insert(chat);
    }
}

pub enum Join {
    Ready,
    Added,
}

pub async fn ensure(ctx: &Ctx, chat: i64) -> Result<Join> {
    if ctx.cfg.mode != Mode::Dual || ctx.joined.has(chat) {
        return Ok(Join::Ready);
    }
    if let Ok(seen) = ctx.client.get_permissions(chat, ctx.user_id).await {
        if seen.is_banned {
            bail!("the assistant is banned in this chat, unban it first");
        }
        if seen.is_member() {
            ctx.joined.add(chat);
            return Ok(Join::Ready);
        }
    }
    let expire = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + INVITE_SECS;
    let invite = ctx
        .client
        .export_invite_link(
            chat,
            Some(expire as i32),
            Some(1),
            false,
            Some("rustymusic".into()),
        )
        .await?;
    let ExportedChatInvite::ChatInviteExported(exported) = invite else {
        bail!("telegram returned no invite link");
    };
    ctx.user.join_link(&exported.link).await?;
    ctx.joined.add(chat);
    tracing::info!(chat, "assistant joined through invite");
    Ok(Join::Added)
}
