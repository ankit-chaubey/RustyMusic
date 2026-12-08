mod admin;
mod auth;
mod cmd;
mod handlers;
mod req;
mod say;
mod search;

use std::sync::Arc;

use ferogram::Client;
use ferogram::update::{IncomingMessage, Update};

use crate::config::{Config, Mode};
use crate::notify::lang::Words;
use crate::player::Player;
use crate::settings::Settings;

pub struct Ctx {
    pub cfg: Arc<Config>,
    pub player: Player,
    pub client: Client,
    pub settings: Arc<Settings>,
    pub admins: admin::Admins,
    pub searches: search::Searches,
}

impl Ctx {
    pub fn new(cfg: Arc<Config>, player: Player, client: Client, settings: Arc<Settings>) -> Self {
        Self {
            cfg,
            player,
            client,
            settings,
            admins: admin::Admins::default(),
            searches: search::Searches::default(),
        }
    }

    pub fn words(&self, chat: i64) -> &'static Words {
        self.settings.get(chat).lang.words()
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

async fn handle(ctx: &Ctx, msg: &IncomingMessage) {
    let Some(text) = msg.text() else { return };
    let Some(cmd) = cmd::parse(text, &ctx.cfg.prefixes) else {
        return;
    };
    if auth::allowed(&ctx.cfg, msg) {
        handlers::dispatch(ctx, msg, cmd).await;
    }
}
