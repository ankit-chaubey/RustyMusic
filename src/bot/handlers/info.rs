use crate::bot::Ctx;
use crate::bot::say::Say;
use crate::notify::text;

pub async fn queue(ctx: &Ctx, say: &Say, chat: i64) {
    let line = match ctx.player.status(chat).await {
        Some(status) => text::status(&status),
        None => text::idle(),
    };
    say.text(line).await;
}

pub async fn ping(say: &Say) {
    let line = match tgcalls::ping_ms() {
        Ok(ms) => format!("pong, ntgcalls {ms:.2} ms"),
        Err(e) => text::failed(&e.into()),
    };
    say.text(line).await;
}
