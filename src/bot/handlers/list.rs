// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::bot::req::Req;
use crate::media::flat;
use crate::notify::lang::fill;
use crate::notify::text;
use crate::player::Entry;
use crate::player::track::Kind;
use crate::util::ids;

pub async fn playlist(r: &Req<'_>, kind: Kind) {
    let w = r.w();
    if r.arg.is_empty() {
        return r.say.text(fill(w.playlist_usage, &[&r.prefix()])).await;
    }
    let status = r.say.send(w.fetching).await;
    match flat::list(&r.ctx.cfg.dl, r.arg).await {
        Ok(hits) if !hits.is_empty() => {
            let by = ids::who(r.msg).await;
            let entries = hits
                .into_iter()
                .map(|h| Entry {
                    query: h.url,
                    kind,
                    by: by.clone(),
                })
                .collect();
            let count = r.ctx.player.add(r.chat, entries);
            r.say
                .edit(status, fill(w.playlist_added, &[&count.to_string()]))
                .await;
        }
        Ok(_) => r.say.edit(status, w.playlist_none).await,
        Err(e) => r.say.edit(status, text::failed(w, &e)).await,
    }
}

pub async fn shuffle(r: &Req<'_>) {
    let w = r.w();
    match r.ctx.player.shuffle(r.chat) {
        Some(count) => r.say.text(fill(w.shuffled, &[&count.to_string()])).await,
        None => r.say.text(w.shuffle_none).await,
    }
}
