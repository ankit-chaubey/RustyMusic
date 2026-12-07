mod app;
mod bot;
mod clients;
mod config;
mod media;
mod notify;
mod player;
mod util;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let cfg = config::Config::load()?;
    util::log::init(&cfg.log);
    app::run(cfg).await
}
