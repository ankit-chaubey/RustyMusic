// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::bot::req::Req;
use crate::notify::lang::fill;

pub async fn show(r: &Req<'_>) {
    let w = r.w();
    let chat = r.ctx.settings.get(r.chat);
    let flag = |on| if on { w.on } else { w.off };
    let allowed = chat.auth.len().to_string();
    let out = fill(
        w.settings,
        &[
            flag(chat.admin_only),
            &chat.lang,
            flag(chat.clean),
            &allowed,
        ],
    );
    r.say.text(out).await;
}

fn toggle(arg: &str, now: bool) -> bool {
    match arg.to_ascii_lowercase().as_str() {
        "on" | "yes" | "1" => true,
        "off" | "no" | "0" => false,
        _ => !now,
    }
}

pub async fn admin_only(r: &Req<'_>) {
    let to = toggle(r.arg, r.ctx.settings.get(r.chat).admin_only);
    r.ctx.settings.update(r.chat, |c| c.admin_only = to);
    r.say.text(r.w().saved).await;
    show(r).await;
}

pub async fn clean_mode(r: &Req<'_>) {
    let to = toggle(r.arg, r.ctx.settings.get(r.chat).clean);
    r.ctx.settings.update(r.chat, |c| c.clean = to);
    r.say.text(r.w().saved).await;
    show(r).await;
}

pub async fn lang(r: &Req<'_>) {
    let code = r.arg.trim().to_ascii_lowercase();
    let locales = r.ctx.settings.locales();
    if !locales.has(&code) {
        return r.say.text(fill(r.w().bad_lang, &[&locales.codes()])).await;
    }
    r.ctx.settings.update(r.chat, |c| c.lang = code.clone());
    r.say.text(r.ctx.words(r.chat).saved).await;
}

async fn target(r: &Req<'_>) -> Option<i64> {
    if let Ok(id) = r.arg.trim().parse::<i64>() {
        return Some(id);
    }
    r.msg
        .get_reply()
        .await
        .ok()
        .flatten()
        .and_then(|m| m.sender_user_id())
}

pub async fn auth(r: &Req<'_>) {
    let w = r.w();
    let Some(id) = target(r).await else {
        return r.say.text(fill(w.auth_usage, &[&r.prefix()])).await;
    };
    r.ctx.settings.update(r.chat, |c| {
        if !c.auth.contains(&id) {
            c.auth.push(id);
        }
    });
    r.say.text(w.auth_added).await;
}

pub async fn unauth(r: &Req<'_>) {
    let w = r.w();
    let Some(id) = target(r).await else {
        return r.say.text(fill(w.auth_usage, &[&r.prefix()])).await;
    };
    r.ctx
        .settings
        .update(r.chat, |c| c.auth.retain(|x| *x != id));
    r.say.text(w.auth_removed).await;
}

pub async fn auth_list(r: &Req<'_>) {
    let w = r.w();
    let ids = r.ctx.settings.get(r.chat).auth;
    if ids.is_empty() {
        return r.say.text(w.auth_empty).await;
    }
    let joined = ids
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    r.say.text(fill(w.auth_list, &[&joined])).await;
}

pub async fn autoplay(r: &Req<'_>) {
    let w = r.w();
    let to = toggle(r.arg, r.ctx.settings.get(r.chat).autoplay);
    r.ctx.settings.update(r.chat, |c| c.autoplay = to);
    let flag = if to { w.on } else { w.off };
    r.say.text(fill(w.autoplay, &[flag])).await;
    if to {
        r.ctx.player.refill(r.chat);
    }
}
