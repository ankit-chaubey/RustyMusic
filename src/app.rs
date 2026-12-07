use std::sync::Arc;

use anyhow::Result;
use ferogram::Client;

use crate::bot::{self, Ctx};
use crate::clients::Clients;
use crate::config::{Config, Mode};
use crate::media;
use crate::notify::Notifier;
use crate::player::Player;

pub async fn run(cfg: Config) -> Result<()> {
    tracing::info!(mode = ?cfg.mode, prefixes = ?cfg.prefixes, "starting rustymusic");
    tokio::fs::create_dir_all(&cfg.dl.dir).await?;
    media::sweep(&cfg.dl.dir);

    let clients = Clients::connect(&cfg).await?;
    identify("userbot", &clients.user).await;
    if let Some(bot) = &clients.bot {
        identify("bot", bot).await;
    }
    if cfg.bot.is_some() && cfg.sudo.is_empty() && !cfg.public {
        tracing::warn!("bot mode with no SUDO_IDS and PUBLIC=false, nobody can run commands");
    }

    let notify = Notifier::new(clients.front().clone());
    let player = Player::new(clients.user.clone(), notify, cfg.quality, &cfg.bins);
    if cfg.mode == Mode::Dual {
        drain(clients.user.clone());
    }

    let ctx = Arc::new(Ctx {
        client: clients.front().clone(),
        player: player.clone(),
        cfg: Arc::new(cfg),
    });
    let listener = tokio::spawn(bot::run(ctx));
    tokio::select! {
        _ = tokio::signal::ctrl_c() => tracing::info!("shutting down"),
        _ = listener => tracing::warn!("update stream closed"),
    }
    player.shutdown().await;
    Ok(())
}

async fn identify(role: &str, client: &Client) {
    match client.get_me().await {
        Ok(me) => tracing::info!(role, id = me.id, username = ?me.username, "signed in"),
        Err(e) => tracing::warn!(role, "get_me failed: {e}"),
    }
}

fn drain(client: Client) {
    tokio::spawn(async move {
        let mut stream = client.stream_updates();
        while stream.next().await.is_some() {}
    });
}
