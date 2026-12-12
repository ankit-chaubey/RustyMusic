// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::bot::req::Req;
use crate::notify::lang::fill;
use crate::notify::text;
use crate::player::{Reason, Skip};
use crate::util::time::{self, Jump, clock};

fn line(r: &Req<'_>, result: Result<(), Reason>, ok: &str) -> String {
    match result {
        Ok(()) => ok.to_owned(),
        Err(e) => text::reason(r.w(), &e),
    }
}

pub async fn pause(r: &Req<'_>) {
    let result = r.ctx.player.pause(r.chat).await;
    r.say.text(line(r, result, r.w().paused_ok)).await;
}

pub async fn resume(r: &Req<'_>) {
    let result = r.ctx.player.resume(r.chat).await;
    r.say.text(line(r, result, r.w().resumed_ok)).await;
}

pub async fn skip(r: &Req<'_>) {
    let w = r.w();
    let out = match r.ctx.player.skip(r.chat).await {
        Skip::Next => w.skipped,
        Skip::Last => w.skipped_last,
        Skip::Idle => w.nothing_playing,
    };
    r.say.text(out).await;
}

pub async fn stop(r: &Req<'_>) {
    let w = r.w();
    let out = match r.ctx.player.stop(r.chat).await {
        true => w.stopped,
        false => w.nothing_playing,
    };
    r.say.text(out).await;
}

pub async fn remove(r: &Req<'_>) {
    let w = r.w();
    let out = match r.ctx.player.remove(r.chat) {
        Ok(brief) => fill(w.removed, &[&text::esc(&brief.title)]),
        Err(e) => text::reason(w, &e),
    };
    r.say.text(out).await;
}

pub async fn replay(r: &Req<'_>) {
    let w = r.w();
    let out = match r
        .ctx
        .player
        .seek(r.chat, Jump::To(std::time::Duration::ZERO))
        .await
    {
        Ok(_) => w.replayed.to_owned(),
        Err(e) => text::reason(w, &e),
    };
    r.say.text(out).await;
}

pub async fn looping(r: &Req<'_>) {
    let w = r.w();
    let to = match r.arg.to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    };
    let out = match r.ctx.player.looping(r.chat, to) {
        Ok(true) => w.loop_on.to_owned(),
        Ok(false) => w.loop_off.to_owned(),
        Err(e) => text::reason(w, &e),
    };
    r.say.text(out).await;
}

pub async fn seek(r: &Req<'_>) {
    let w = r.w();
    let Some(jump) = time::jump(r.arg) else {
        return r.say.text(w.bad_time).await;
    };
    let out = match r.ctx.player.seek(r.chat, jump).await {
        Ok(at) => fill(w.seeked, &[&clock(at)]),
        Err(e) => text::reason(w, &e),
    };
    r.say.text(out).await;
}

pub async fn volume(r: &Req<'_>) {
    let w = r.w();
    let Ok(percent) = r.arg.parse::<u32>() else {
        return r.say.text(w.bad_volume).await;
    };
    let user = match r.msg.get_reply().await {
        Ok(Some(reply)) => reply.sender_user_id(),
        _ => None,
    };
    let out = match r.ctx.player.volume(r.chat, user, percent).await {
        Ok(()) => fill(w.volume_ok, &[&percent.to_string()]),
        Err(e) => text::reason(w, &e),
    };
    r.say.text(out).await;
}
