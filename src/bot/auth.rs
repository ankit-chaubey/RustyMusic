// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::update::IncomingMessage;

use super::Ctx;
use crate::config::Config;
use crate::util::ids;

pub enum Verdict {
    Yes,
    No,
    Admins,
}

pub fn trusted(cfg: &Config, outgoing: bool, user: Option<i64>) -> bool {
    outgoing || user.is_some_and(|id| cfg.sudo.contains(&id))
}

pub fn permitted(ctx: &Ctx, chat: Option<i64>, user: Option<i64>) -> bool {
    ctx.cfg.public
        || user.is_some_and(|id| ctx.cfg.sudo.contains(&id))
        || chat
            .zip(user)
            .is_some_and(|(c, u)| ctx.settings.get(c).auth.contains(&u))
}

pub fn allowed(ctx: &Ctx, msg: &IncomingMessage) -> bool {
    msg.outgoing() || permitted(ctx, ids::supergroup(msg), msg.sender_user_id())
}

pub async fn gate(
    ctx: &Ctx,
    chat: i64,
    user: Option<i64>,
    outgoing: bool,
    manage: bool,
) -> Verdict {
    if trusted(&ctx.cfg, outgoing, user) {
        return Verdict::Yes;
    }
    let rules = ctx.settings.get(chat);
    if !manage && user.is_some_and(|id| rules.auth.contains(&id)) {
        return Verdict::Yes;
    }
    if !(manage || rules.admin_only) {
        return Verdict::Yes;
    }
    match user {
        Some(id) if ctx.admins.check(&ctx.client, chat, id).await => Verdict::Yes,
        _ => Verdict::Admins,
    }
}
