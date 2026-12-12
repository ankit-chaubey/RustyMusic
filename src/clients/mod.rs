// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::Result;
use ferogram::{Client, ShutdownToken};

use crate::config::{BotLogin, Config, Login};

pub struct Clients {
    pub user: Client,
    pub bot: Option<Client>,
    _guards: Vec<ShutdownToken>,
}

impl Clients {
    pub async fn connect(cfg: &Config) -> Result<Self> {
        let (user, guard) = user(cfg, &cfg.user).await?;
        let mut guards = vec![guard];
        let bot = match &cfg.bot {
            Some(login) => {
                let (client, guard) = bot(cfg, login).await?;
                guards.push(guard);
                Some(client)
            }
            None => None,
        };
        Ok(Self {
            user,
            bot,
            _guards: guards,
        })
    }

    pub fn front(&self) -> &Client {
        self.bot.as_ref().unwrap_or(&self.user)
    }
}

async fn user(cfg: &Config, login: &Login) -> Result<(Client, ShutdownToken)> {
    let builder = Client::builder()
        .api_id(cfg.api_id)
        .api_hash(cfg.api_hash.as_str());
    let builder = match &login.string {
        Some(s) => builder.session_string(s.as_str()),
        None => builder.session(&login.session),
    };
    Ok(builder.connect_and_login().await?)
}

async fn bot(cfg: &Config, login: &BotLogin) -> Result<(Client, ShutdownToken)> {
    let (client, guard) = Client::builder()
        .api_id(cfg.api_id)
        .api_hash(cfg.api_hash.as_str())
        .session(&login.session)
        .connect()
        .await?;
    if !client.is_authorized().await? {
        client.bot_sign_in(&login.token).await?;
        client.save_session().await?;
    }
    Ok((client, guard))
}
