mod config;
mod handlers;
mod health;
mod invite;
mod membership;
mod storage;

use std::env;
use std::process::ExitCode;

use config::Config;
use handlers::{callback_handler, chat_member_handler, command_handler, Command, RateLimiter};
use storage::Storage;
use teloxide::prelude::*;
use teloxide::types::Recipient;

#[tokio::main]
async fn main() -> ExitCode {
    if env::args().any(|arg| arg == "healthcheck") {
        config::load_env();
        let port = env::var("HEALTH_PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(8080);
        return match health::probe(port).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut config = Config::from_env()?;
    let bot = Bot::new(&config.bot_token);

    if config.source_channel_url.is_none() {
        match bot.get_chat(config.source_channel.clone()).await {
            Ok(chat) => {
                if let Some(invite_link) = chat.invite_link() {
                    config.source_channel_url = Some(invite_link.to_string());
                } else if let Some(username) = chat.username() {
                    config.source_channel_url = Some(format!("https://t.me/{username}"));
                }
            }
            Err(error) => tracing::warn!(%error, "Could not resolve source channel invite URL"),
        }
    }

    if config.admin_ids.is_empty() {
        tracing::warn!("ADMIN_IDS is empty; admin commands will be denied");
    }

    let storage = Storage::connect(&config.turso_database_url, &config.turso_auth_token).await?;
    storage.ping().await?;
    let settings = storage.settings().await?;
    tracing::info!(
        paid_mode = settings.paid_mode,
        "Loaded bot settings from Turso"
    );

    let health_storage = storage.clone();
    let health_port = config.health_port;
    tokio::spawn(async move {
        health::serve(health_port, health_storage).await;
    });

    let limiter = RateLimiter::default();

    tracing::info!(
        source = %recipient_label(&config.source_channel),
        target = %recipient_label(&config.target_channel),
        "Telegram invite bot started"
    );

    let handler = dptree::entry()
        .branch(
            Update::filter_message()
                .filter_command::<Command>()
                .endpoint(command_handler),
        )
        .branch(Update::filter_callback_query().endpoint(callback_handler))
        .branch(Update::filter_chat_member().endpoint(chat_member_handler));

    let mut dispatcher = Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![config, storage, limiter])
        .enable_ctrlc_handler()
        .build();

    let shutdown_token = dispatcher.shutdown_token();
    tokio::spawn(async move {
        wait_for_shutdown_signal().await;
        tracing::info!("Shutdown signal received");
        match shutdown_token.shutdown() {
            Ok(fut) => fut.await,
            Err(error) => tracing::warn!(%error, "Dispatcher was already idle"),
        }
    });

    dispatcher.dispatch().await;
    tracing::info!("Telegram invite bot stopped");
    Ok(())
}

async fn wait_for_shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}

fn recipient_label(recipient: &Recipient) -> String {
    match recipient {
        Recipient::Id(id) => id.0.to_string(),
        Recipient::ChannelUsername(username) => username.clone(),
    }
}
