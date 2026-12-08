mod conf;
mod control;
mod info;
mod list;
pub mod play;

use ferogram::update::IncomingMessage;

use super::auth::{self, Verdict};
use super::cmd::Cmd;
use super::req::Req;
use super::say::Say;
use super::{Ctx, search};
use crate::notify::lang::Lang;
use crate::notify::text;
use crate::player::track::Kind;
use crate::util::ids;

fn known(name: &str) -> bool {
    matches!(
        name,
        "play"
            | "p"
            | "vplay"
            | "vp"
            | "radio"
            | "playlist"
            | "pl"
            | "vplaylist"
            | "vpl"
            | "shuffle"
            | "search"
            | "vsearch"
            | "pause"
            | "resume"
            | "skip"
            | "next"
            | "stop"
            | "end"
            | "loop"
            | "seek"
            | "volume"
            | "vol"
            | "queue"
            | "q"
            | "lyrics"
            | "settings"
            | "adminonly"
            | "lang"
    )
}

fn manage(name: &str) -> bool {
    matches!(name, "adminonly" | "lang")
}

pub async fn dispatch(ctx: &Ctx, msg: &IncomingMessage, cmd: Cmd<'_>) {
    let Some(say) = Say::new(&ctx.client, msg) else {
        return;
    };
    let name = cmd.name.as_str();
    let chat = ids::supergroup(msg);
    let w = chat.map_or(Lang::default().words(), |c| ctx.words(c));
    match name {
        "help" | "start" => return say.text(text::help(w, ctx.cfg.prefixes[0])).await,
        "ping" => return info::ping(&say).await,
        _ if !known(name) => return,
        _ => {}
    }
    let Some(chat) = chat else {
        return say.text(w.groups_only).await;
    };
    match auth::gate(
        ctx,
        chat,
        msg.sender_user_id(),
        msg.outgoing(),
        manage(name),
    )
    .await
    {
        Verdict::Yes => {}
        Verdict::Admins => return say.text(w.admins_only).await,
        Verdict::No => return,
    }
    tracing::info!(chat, cmd = name, "command");
    route(
        &Req {
            ctx,
            msg,
            say,
            chat,
            arg: cmd.arg,
        },
        name,
    )
    .await;
}

async fn route(r: &Req<'_>, name: &str) {
    match name {
        "play" | "p" => play::run(r, Kind::Audio).await,
        "vplay" | "vp" => play::run(r, Kind::Video).await,
        "radio" => play::radio(r).await,
        "playlist" | "pl" => list::playlist(r, Kind::Audio).await,
        "vplaylist" | "vpl" => list::playlist(r, Kind::Video).await,
        "shuffle" => list::shuffle(r).await,
        "search" => search::run(r, Kind::Audio).await,
        "vsearch" => search::run(r, Kind::Video).await,
        "pause" => control::pause(r).await,
        "resume" => control::resume(r).await,
        "skip" | "next" => control::skip(r).await,
        "stop" | "end" => control::stop(r).await,
        "loop" => control::looping(r).await,
        "seek" => control::seek(r).await,
        "volume" | "vol" => control::volume(r).await,
        "lyrics" => info::lyrics(r).await,
        "settings" => conf::show(r).await,
        "adminonly" => conf::admin_only(r).await,
        "lang" => conf::lang(r).await,
        _ => info::queue(r).await,
    }
}
