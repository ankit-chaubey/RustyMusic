use std::time::Instant;

use anyhow::{Context, Result};
use ferogram::media::Document;
use ferogram::update::IncomingMessage;

use crate::bot::Ctx;
use crate::bot::say::Say;
use crate::media::{Fetched, local, ytdlp};
use crate::notify::text;
use crate::player::Place;
use crate::player::track::{Kind, Track};
use crate::util::ids;

enum Input {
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

async fn get(ctx: &Ctx, input: &Input, want: Kind) -> Result<(Fetched, Kind)> {
    match input {
        Input::File(msg, doc) => {
            let have = local::kind(doc).context("that file is not audio or video")?;
            let kind = if want == Kind::Video {
                have
            } else {
                Kind::Audio
            };
            Ok((local::save(msg, doc, &ctx.cfg.dl.dir).await?, kind))
        }
        Input::Query(q) => Ok((ytdlp::fetch(&ctx.cfg.dl, q, want).await?, want)),
    }
}

pub async fn run(ctx: &Ctx, say: &Say, msg: &IncomingMessage, chat: i64, arg: &str, want: Kind) {
    let Some(input) = input(msg, arg).await else {
        return say.text(text::usage(ctx.cfg.prefixes[0])).await;
    };
    let Some(ticket) = ctx.player.reserve(chat) else {
        return say.text(text::full()).await;
    };
    let status = say.send(text::fetching()).await;
    let by = ids::who(msg).await;
    let began = Instant::now();
    match get(ctx, &input, want).await {
        Ok((fetched, kind)) => {
            tracing::info!(chat, title = %fetched.title, ms = began.elapsed().as_millis() as u64, "ready");
            let track = Track::new(fetched, kind, by);
            let info = track.info.clone();
            match ticket.fill(track).await {
                Place::Now => say.wipe(status).await,
                Place::Next => say.edit(status, text::queued(&info)).await,
            }
        }
        Err(e) => {
            tracing::warn!(chat, "fetch failed: {e:#}");
            say.edit(status, text::failed(&e)).await;
        }
    }
}
