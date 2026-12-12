// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Instant;

use anyhow::{Context, Result};
use ferogram::media::Document;
use ferogram::update::IncomingMessage;

use crate::bot::Ctx;
use crate::bot::req::Req;
use crate::bot::say::Say;
use crate::media::{get, live, local};
use crate::notify::lang::fill;
use crate::notify::text;
use crate::player::track::{Kind, Track};
use crate::player::{Place, Ticket};
use crate::util::ids;

pub enum Input {
    File(Box<IncomingMessage>, Document),
    Query(String),
}

async fn input(msg: &IncomingMessage, arg: &str) -> Option<Input> {
    if let Some(doc) = msg.document() {
        return Some(Input::File(Box::new(msg.clone()), doc));
    }
    if let Ok(Some(reply)) = msg.get_reply().await {
        if let Some(doc) = reply.document() {
            return Some(Input::File(Box::new(reply), doc));
        }
        let quoted = reply.text().map(str::trim).filter(|t| !t.is_empty());
        if let (true, Some(t)) = (arg.is_empty(), quoted) {
            return Some(Input::Query(t.to_owned()));
        }
    }
    (!arg.is_empty()).then(|| Input::Query(arg.to_owned()))
}

async fn build(ctx: &Ctx, input: &Input, want: Kind, by: String) -> Result<Track> {
    match input {
        Input::File(msg, doc) => {
            let have = local::kind(doc).context("that file is not audio or video")?;
            let kind = if want == Kind::Video {
                have
            } else {
                Kind::Audio
            };
            let saved = local::save(msg, doc, &ctx.cfg.dl.dir).await?;
            Ok(Track::new(saved, kind, by))
        }
        Input::Query(q) => get::track(&ctx.cfg, q, want, by).await,
    }
}

pub async fn run(r: &Req<'_>, want: Kind, front: bool) {
    let Some(input) = input(r.msg, r.arg).await else {
        return r.say.text(text::usage(r.w(), r.ctx.cfg.prefixes[0])).await;
    };
    deliver(
        r.ctx,
        &r.say,
        r.chat,
        ids::who(r.msg).await,
        input,
        want,
        front,
    )
    .await;
}

fn ticket(ctx: &Ctx, chat: i64, front: bool) -> Option<Ticket> {
    match front {
        true => ctx.player.reserve_front(chat),
        false => ctx.player.reserve(chat),
    }
}

pub async fn deliver(
    ctx: &Ctx,
    say: &Say,
    chat: i64,
    by: String,
    input: Input,
    want: Kind,
    front: bool,
) {
    let w = ctx.words(chat);
    let Some(ticket) = ticket(ctx, chat, front) else {
        return say.text(text::full(w)).await;
    };
    let status = say.send(w.fetching).await;
    let began = Instant::now();
    match build(ctx, &input, want, by).await {
        Ok(track) => {
            tracing::info!(chat, title = %track.info.title, ms = began.elapsed().as_millis() as u64, "ready");
            let info = track.info.clone();
            match ticket.fill(track).await {
                Place::Now => say.wipe(status).await,
                Place::Next => say.edit(status, text::queued(w, &info)).await,
            }
        }
        Err(e) => {
            tracing::warn!(chat, "fetch failed: {e:#}");
            say.edit(status, text::failed(w, &e)).await;
        }
    }
}

pub async fn radio(r: &Req<'_>) {
    let w = r.w();
    if r.arg.is_empty() {
        return r.say.text(fill(w.radio_usage, &[&r.prefix()])).await;
    }
    let Some(ticket) = r.ctx.player.reserve(r.chat) else {
        return r.say.text(text::full(w)).await;
    };
    let status = r.say.send(w.fetching).await;
    let found = live::resolve(&r.ctx.cfg.dl, r.arg).await;
    let track = Track::live(
        found.url,
        r.arg.to_owned(),
        found.title,
        ids::who(r.msg).await,
    );
    let info = track.info.clone();
    match ticket.fill(track).await {
        Place::Now => r.say.wipe(status).await,
        Place::Next => r.say.edit(status, text::queued(w, &info)).await,
    }
}
