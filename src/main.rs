// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod app;
mod bot;
mod clean;
mod clients;
mod config;
mod media;
mod notify;
mod player;
mod settings;
mod util;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let cfg = config::Config::load()?;
    util::log::init(&cfg.log);
    app::run(cfg).await
}
