// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use anyhow::Result;
use ferogram::Client;

use crate::bot::{self, Ctx};
use crate::clean::Cleaner;
use crate::clients::Clients;
use crate::config::{Config, Mode};
use crate::media;
use crate::notify::Notifier;
use crate::notify::lang::Locales;
use crate::player::Player;
use crate::settings::Settings;

pub async fn run(cfg: Config) -> Result<()> {
    let cfg = Arc::new(cfg);
    tracing::info!(mode = ?cfg.mode, prefixes = ?cfg.prefixes, "starting rustymusic");
    tokio::fs::create_dir_all(&cfg.dl.dir).await?;
    media::sweep(&cfg.dl.dir);

    let clients = Clients::connect(&cfg).await?;
    let me = clients.user.get_me().await?;
    tracing::info!(id = me.id, username = ?me.username, "userbot signed in");
    if let Some(bot) = &clients.bot {
        announce(bot).await;
    }
    if cfg.bot.is_some() && cfg.sudo.is_empty() && !cfg.public {
        tracing::warn!("bot mode with no SUDO_IDS and PUBLIC=false, nobody can run commands");
    }

    let settings = Arc::new(Settings::load(
        cfg.settings.clone(),
        Locales::load(&cfg.locales)?,
    ));
    let clean = Cleaner::new(clients.front().clone(), settings.clone(), cfg.clean_delay);
    let notify = Notifier::new(
        clients.front().clone(),
        clean.clone(),
        cfg.mode == Mode::Dual,
    );
    let player = Player::new(
        clients.user.clone(),
        notify,
        cfg.clone(),
        settings.clone(),
        me.id,
    );
    if cfg.mode == Mode::Dual {
        feed(clients.user.clone(), player.clone());
    }

    let ctx = Arc::new(Ctx::new(
        cfg,
        player.clone(),
        &clients,
        settings,
        clean,
        me.id,
    ));
    let listener = tokio::spawn(bot::run(ctx));
    tokio::select! {
        _ = tokio::signal::ctrl_c() => tracing::info!("shutting down"),
        _ = listener => tracing::warn!("update stream closed"),
    }
    player.shutdown().await;
    Ok(())
}

async fn announce(client: &Client) {
    match client.get_me().await {
        Ok(me) => tracing::info!(id = me.id, username = ?me.username, "bot signed in"),
        Err(e) => tracing::warn!("bot get_me failed: {e}"),
    }
}

fn feed(client: Client, player: Player) {
    tokio::spawn(async move {
        let mut stream = client.stream_updates();
        while let Some(update) = stream.next().await {
            player.feed(update).await;
        }
    });
}
