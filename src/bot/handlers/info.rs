// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::bot::Ctx;
use crate::bot::req::Req;
use crate::bot::say::Say;
use crate::media::lyrics;
use crate::notify::lang::fill;
use crate::notify::text;

pub async fn queue(r: &Req<'_>) {
    let w = r.w();
    let out = match r.ctx.player.status(r.chat).await {
        Some(status) => text::status(w, &status),
        None => text::idle(w),
    };
    r.say.text(out).await;
}

pub async fn lyrics(r: &Req<'_>) {
    let w = r.w();
    let query = match r.arg.is_empty() {
        true => r.ctx.player.status(r.chat).await.map(|s| s.now.title),
        false => Some(r.arg.to_owned()),
    };
    let Some(query) = query else {
        return r.say.text(w.lyrics_usage.replace("{0}", &r.prefix())).await;
    };
    match lyrics::find(&r.ctx.cfg.lyrics, &query).await {
        Ok(Some(found)) => r.say.text(text::lyrics(&found)).await,
        Ok(None) => r.say.text(w.lyrics_none).await,
        Err(e) => r.say.text(text::failed(w, &e)).await,
    }
}

pub async fn ping(say: &Say) {
    let out = match tgcalls::ping_ms() {
        Ok(ms) => format!("pong, ntgcalls {ms:.2} ms"),
        Err(e) => format!("ntgcalls error: {e}"),
    };
    say.text(out).await;
}

pub async fn position(r: &Req<'_>) {
    let w = r.w();
    let out = match r.ctx.player.status(r.chat).await {
        Some(status) => text::position(w, &status),
        None => w.nothing_playing.to_owned(),
    };
    r.say.text(out).await;
}

pub async fn active(ctx: &Ctx, say: &Say) {
    let count = ctx.player.active().await.to_string();
    say.text(fill(ctx.settings.default_words().active, &[&count]))
        .await;
}
