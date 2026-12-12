// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::VecDeque;
use std::sync::Mutex;

use ferogram::keyboard::{Button, InlineKeyboard};
use ferogram::update::CallbackQuery;

use super::Ctx;
use super::auth::{self, Verdict};
use super::handlers::play::{Input, deliver};
use super::join::{self, Join};
use super::req::Req;
use super::say::Say;
use crate::config::Mode;
use crate::media::flat::{self, Hit};
use crate::notify::text;
use crate::player::track::Kind;
use crate::util::ids;
use crate::util::time::clock;

const KEPT: usize = 64;
const SHOWN: usize = 5;

struct Found {
    hits: Vec<Hit>,
    kind: Kind,
}

#[derive(Default)]
pub struct Searches {
    sets: Mutex<VecDeque<((i64, i32), Found)>>,
}

impl Searches {
    fn put(&self, key: (i64, i32), found: Found) {
        let mut sets = self.sets.lock().unwrap();
        if sets.len() >= KEPT {
            sets.pop_front();
        }
        sets.push_back((key, found));
    }

    fn get(&self, key: (i64, i32), index: usize) -> Option<(String, Kind)> {
        let sets = self.sets.lock().unwrap();
        let (_, found) = sets.iter().find(|(k, _)| *k == key)?;
        Some((found.hits.get(index)?.url.clone(), found.kind))
    }
}

fn keyboard(hits: &[Hit]) -> InlineKeyboard {
    hits.iter()
        .enumerate()
        .fold(InlineKeyboard::new(), |kb, (i, hit)| {
            let title: String = hit.title.chars().take(48).collect();
            let label = match hit.length {
                Some(len) => format!("{}. {title} ({})", i + 1, clock(len)),
                None => format!("{}. {title}", i + 1),
            };
            kb.row([Button::callback(label, format!("s:{i}"))])
        })
}

pub async fn run(r: &Req<'_>, kind: Kind) {
    let w = r.w();
    if r.ctx.cfg.mode != Mode::Dual {
        return r.say.text(w.bot_only).await;
    }
    if r.arg.is_empty() {
        return r.say.text(text::usage(w, r.ctx.cfg.prefixes[0])).await;
    }
    match flat::search(&r.ctx.cfg.dl, r.arg, SHOWN).await {
        Ok(hits) if !hits.is_empty() => {
            let markup = keyboard(&hits).into_markup();
            if let Some(sent) = r.say.keyboard(w.search_pick, markup).await {
                r.ctx
                    .searches
                    .put((r.chat, sent.id()), Found { hits, kind });
            }
        }
        Ok(_) => r.say.text(w.search_none).await,
        Err(e) => r.say.text(text::failed(w, &e)).await,
    }
}

pub async fn pick(ctx: &Ctx, cb: CallbackQuery) {
    let peer = cb.chat_peer.clone();
    let (Some(peer), Some(id)) = (peer, cb.message_id) else {
        return;
    };
    let Some(chat) = ids::channel(&peer) else {
        return;
    };
    let w = ctx.words(chat);
    let user = Some(cb.user_id);
    let verdict = match auth::permitted(ctx, Some(chat), user) {
        true => auth::gate(ctx, chat, user, false, false).await,
        false => Verdict::No,
    };
    let reply = |text: &str| cb.answer().text(text.to_owned()).send(&ctx.client);
    match verdict {
        Verdict::No => return,
        Verdict::Admins => return drop(reply(w.admins_only).await),
        Verdict::Yes => {}
    }
    let index = cb
        .data()
        .and_then(|d| d.strip_prefix("s:"))
        .and_then(|n| n.parse().ok());
    let Some((url, kind)) = index.and_then(|i| ctx.searches.get((chat, id), i)) else {
        return drop(reply(w.expired).await);
    };
    match join::ensure(ctx, chat).await {
        Ok(Join::Ready | Join::Added) => {}
        Err(e) => return drop(reply(&text::esc(&format!("{e:#}"))).await),
    }
    let _ = reply(w.picked).await;
    let by = match ctx.client.get_users_by_id(&[cb.user_id]).await {
        Ok(users) => users
            .into_iter()
            .flatten()
            .next()
            .map_or_else(|| "unknown".into(), |u| u.full_name()),
        Err(_) => "unknown".into(),
    };
    let say = Say::at(ctx, peer, id);
    tracing::info!(chat, "search pick");
    deliver(ctx, &say, chat, by, Input::Query(url), kind, false).await;
}
