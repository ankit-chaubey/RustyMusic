use anyhow::Result;

use crate::bot::Ctx;
use crate::bot::say::Say;
use crate::notify::text;
use crate::player::Skip;

fn reply(result: Result<()>, ok: &str) -> String {
    match result {
        Ok(()) => ok.into(),
        Err(e) => text::failed(&e),
    }
}

pub async fn pause(ctx: &Ctx, say: &Say, chat: i64) {
    say.text(reply(ctx.player.pause(chat).await, "Paused"))
        .await;
}

pub async fn resume(ctx: &Ctx, say: &Say, chat: i64) {
    say.text(reply(ctx.player.resume(chat).await, "Resumed"))
        .await;
}

pub async fn skip(ctx: &Ctx, say: &Say, chat: i64) {
    let line = match ctx.player.skip(chat).await {
        Skip::Next => "Skipped",
        Skip::Last => "Skipped, queue finished, left the voice chat",
        Skip::Idle => "Nothing is playing",
    };
    say.text(line).await;
}

pub async fn stop(ctx: &Ctx, say: &Say, chat: i64) {
    let line = match ctx.player.stop(chat).await {
        true => "Stopped and left the voice chat",
        false => "Nothing is playing",
    };
    say.text(line).await;
}
