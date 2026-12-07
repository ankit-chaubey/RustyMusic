mod control;
mod info;
mod play;

use ferogram::update::IncomingMessage;

use super::Ctx;
use super::cmd::Cmd;
use super::say::Say;
use crate::notify::text;
use crate::player::track::Kind;
use crate::util::ids;

const CALLS: [&str; 12] = [
    "play", "p", "vplay", "vp", "pause", "resume", "skip", "next", "stop", "end", "queue", "q",
];

pub async fn dispatch(ctx: &Ctx, msg: &IncomingMessage, cmd: Cmd<'_>) {
    let Some(say) = Say::new(&ctx.client, msg) else {
        return;
    };
    let prefix = ctx.cfg.prefixes[0];
    match cmd.name.as_str() {
        "help" | "start" => say.text(text::help(prefix)).await,
        "ping" => info::ping(&say).await,
        name if CALLS.contains(&name) => {
            let Some(chat) = ids::supergroup(msg) else {
                return say.text(text::groups_only()).await;
            };
            tracing::info!(chat, cmd = name, "command");
            call(ctx, msg, &say, chat, name, cmd.arg).await;
        }
        _ => {}
    }
}

async fn call(ctx: &Ctx, msg: &IncomingMessage, say: &Say, chat: i64, name: &str, arg: &str) {
    match name {
        "play" | "p" => play::run(ctx, say, msg, chat, arg, Kind::Audio).await,
        "vplay" | "vp" => play::run(ctx, say, msg, chat, arg, Kind::Video).await,
        "pause" => control::pause(ctx, say, chat).await,
        "resume" => control::resume(ctx, say, chat).await,
        "skip" | "next" => control::skip(ctx, say, chat).await,
        "stop" | "end" => control::stop(ctx, say, chat).await,
        _ => info::queue(ctx, say, chat).await,
    }
}
