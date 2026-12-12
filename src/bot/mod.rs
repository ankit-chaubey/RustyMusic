// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod admin;
mod auth;
mod cmd;
mod handlers;
mod join;
mod req;
mod say;
mod search;

use std::sync::Arc;

use ferogram::Client;
use ferogram::update::{IncomingMessage, Update};

use crate::clean::Cleaner;
use crate::clients::Clients;
use crate::config::{Config, Mode};
use crate::notify::lang::Words;
use crate::player::Player;
use crate::settings::Settings;

pub struct Ctx {
    pub cfg: Arc<Config>,
    pub player: Player,
    pub client: Client,
    pub user: Client,
    pub user_id: i64,
    pub settings: Arc<Settings>,
    pub clean: Arc<Cleaner>,
    pub admins: admin::Admins,
    pub searches: search::Searches,
    pub joined: join::Joined,
}

impl Ctx {
    pub fn new(
        cfg: Arc<Config>,
        player: Player,
        clients: &Clients,
        settings: Arc<Settings>,
        clean: Arc<Cleaner>,
        user_id: i64,
    ) -> Self {
        Self {
            cfg,
            player,
            client: clients.front().clone(),
            user: clients.user.clone(),
            user_id,
            settings,
            clean,
            admins: admin::Admins::default(),
            searches: search::Searches::default(),
            joined: join::Joined::default(),
        }
    }

    pub fn words(&self, chat: i64) -> &'static Words {
        self.settings.words(chat)
    }
}

pub async fn run(ctx: Arc<Ctx>) {
    let mut stream = ctx.client.stream_updates();
    while let Some(update) = stream.next().await {
        if ctx.cfg.mode == Mode::User {
            let (player, copy) = (ctx.player.clone(), update.clone());
            tokio::spawn(async move { player.feed(copy).await });
        }
        let ctx = ctx.clone();
        match update {
            Update::NewMessage(msg) => {
                tokio::spawn(async move { handle(&ctx, &msg).await });
            }
            Update::CallbackQuery(cb) => {
                tokio::spawn(async move { search::pick(&ctx, cb).await });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
pub fn parse_for_tests(text: &str) -> Option<cmd::Cmd<'_>> {
    cmd::parse(text, &['.', '/'])
}

async fn handle(ctx: &Ctx, msg: &IncomingMessage) {
    let Some(text) = msg.text() else { return };
    let Some(cmd) = cmd::parse(text, &ctx.cfg.prefixes) else {
        return;
    };
    if auth::allowed(ctx, msg) {
        handlers::dispatch(ctx, msg, cmd).await;
    }
}
