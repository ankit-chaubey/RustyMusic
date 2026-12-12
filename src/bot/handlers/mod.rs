// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod conf;
mod control;
mod info;
mod list;
pub mod play;

use ferogram::update::IncomingMessage;

use super::auth::{self, Verdict};
use super::cmd::Cmd;
use super::join::{self, Join};
use super::req::Req;
use super::say::Say;
use super::{Ctx, search};
use crate::config::Mode;
use crate::notify::lang::fill;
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
            | "fplay"
            | "fp"
            | "fvplay"
            | "fvp"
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
            | "remove"
            | "loop"
            | "replay"
            | "seek"
            | "volume"
            | "vol"
            | "queue"
            | "q"
            | "position"
            | "lyrics"
            | "settings"
            | "adminonly"
            | "cleanmode"
            | "lang"
            | "auth"
            | "unauth"
            | "authlist"
            | "autoplay"
    )
}

fn manage(name: &str) -> bool {
    matches!(name, "adminonly" | "cleanmode" | "lang" | "auth" | "unauth")
}

fn needs_assistant(name: &str) -> bool {
    matches!(
        name,
        "play"
            | "p"
            | "vplay"
            | "vp"
            | "fplay"
            | "fp"
            | "fvplay"
            | "fvp"
            | "radio"
            | "playlist"
            | "pl"
            | "vplaylist"
            | "vpl"
    )
}

pub async fn dispatch(ctx: &Ctx, msg: &IncomingMessage, cmd: Cmd<'_>) {
    let Some(say) = Say::new(ctx, msg) else {
        return;
    };
    let name = cmd.name.as_str();
    let chat = ids::supergroup(msg);
    let w = chat.map_or(ctx.settings.default_words(), |c| ctx.words(c));
    match name {
        "help" | "start" => return say.text(text::help(w, ctx.cfg.prefixes[0])).await,
        "ping" => return info::ping(&say).await,
        "active" => {
            if auth::trusted(&ctx.cfg, msg.outgoing(), msg.sender_user_id()) {
                info::active(ctx, &say).await;
            }
            return;
        }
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
    if ctx.cfg.mode == Mode::User && msg.outgoing() {
        ctx.clean.track(chat, msg.id());
    }
    if needs_assistant(name) {
        match join::ensure(ctx, chat).await {
            Ok(Join::Added) => say.text(ctx.words(chat).joined).await,
            Ok(Join::Ready) => {}
            Err(e) => {
                let why = text::esc(&format!("{e:#}"));
                return say.text(fill(ctx.words(chat).join_failed, &[&why])).await;
            }
        }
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
        "play" | "p" => play::run(r, Kind::Audio, false).await,
        "vplay" | "vp" => play::run(r, Kind::Video, false).await,
        "fplay" | "fp" => play::run(r, Kind::Audio, true).await,
        "fvplay" | "fvp" => play::run(r, Kind::Video, true).await,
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
        "remove" => control::remove(r).await,
        "loop" => control::looping(r).await,
        "replay" => control::replay(r).await,
        "seek" => control::seek(r).await,
        "volume" | "vol" => control::volume(r).await,
        "lyrics" => info::lyrics(r).await,
        "position" => info::position(r).await,
        "settings" => conf::show(r).await,
        "adminonly" => conf::admin_only(r).await,
        "cleanmode" => conf::clean_mode(r).await,
        "lang" => conf::lang(r).await,
        "autoplay" => conf::autoplay(r).await,
        "auth" => conf::auth(r).await,
        "unauth" => conf::unauth(r).await,
        "authlist" => conf::auth_list(r).await,
        _ => info::queue(r).await,
    }
}
