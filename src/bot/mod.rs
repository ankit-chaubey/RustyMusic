mod auth;
mod cmd;
mod handlers;
mod say;

use std::sync::Arc;

use ferogram::Client;
use ferogram::update::{IncomingMessage, Update};

use crate::config::Config;
use crate::player::Player;

pub struct Ctx {
    pub cfg: Arc<Config>,
    pub player: Player,
    pub client: Client,
}

pub async fn run(ctx: Arc<Ctx>) {
    let mut stream = ctx.client.stream_updates();
    while let Some(update) = stream.next().await {
        if let Update::NewMessage(msg) = update {
            let ctx = ctx.clone();
            tokio::spawn(async move { handle(&ctx, &msg).await });
        }
    }
}

async fn handle(ctx: &Ctx, msg: &IncomingMessage) {
    let Some(text) = msg.text() else { return };
    let Some(cmd) = cmd::parse(text, &ctx.cfg.prefixes) else {
        return;
    };
    if auth::allowed(&ctx.cfg, msg) {
        handlers::dispatch(ctx, msg, cmd).await;
    }
}
