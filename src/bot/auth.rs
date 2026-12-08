use ferogram::update::IncomingMessage;

use super::Ctx;
use crate::config::Config;

pub enum Verdict {
    Yes,
    No,
    Admins,
}

pub fn permitted(cfg: &Config, user: Option<i64>) -> bool {
    cfg.public || user.is_some_and(|id| cfg.sudo.contains(&id))
}

pub fn allowed(cfg: &Config, msg: &IncomingMessage) -> bool {
    msg.outgoing() || permitted(cfg, msg.sender_user_id())
}

pub async fn gate(
    ctx: &Ctx,
    chat: i64,
    user: Option<i64>,
    outgoing: bool,
    manage: bool,
) -> Verdict {
    if outgoing || user.is_some_and(|id| ctx.cfg.sudo.contains(&id)) {
        return Verdict::Yes;
    }
    if !(manage || ctx.settings.get(chat).admin_only) {
        return Verdict::Yes;
    }
    match user {
        Some(id) if ctx.admins.check(&ctx.client, chat, id).await => Verdict::Yes,
        Some(_) | None => Verdict::Admins,
    }
}
