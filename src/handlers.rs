use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use teloxide::prelude::*;
use teloxide::types::{
    Chat, ChatMemberUpdated, InlineKeyboardButton, InlineKeyboardMarkup, Recipient,
};
use teloxide::utils::command::BotCommands;
use tokio::sync::Mutex;

use crate::config::Config;
use crate::invite;
use crate::membership;
use crate::storage::Storage;

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Buyruqlar:")]
pub enum Command {
    #[command(description = "Botni ishga tushirish")]
    Start,
    #[command(description = "Target kanal uchun bir martalik link olish")]
    Getlink,
}

#[derive(Clone, Default)]
pub struct RateLimiter {
    last_seen: Arc<Mutex<HashMap<u64, Instant>>>,
}

impl RateLimiter {
    pub async fn allow(&self, user_id: u64, window: Duration) -> bool {
        if window.is_zero() {
            return true;
        }

        let mut last_seen = self.last_seen.lock().await;
        let now = Instant::now();
        if let Some(previous) = last_seen.get(&user_id) {
            if now.duration_since(*previous) < window {
                return false;
            }
        }
        last_seen.insert(user_id, now);
        true
    }
}

pub async fn command_handler(
    bot: Bot,
    msg: Message,
    cmd: Command,
    config: Config,
    storage: Storage,
    limiter: RateLimiter,
) -> ResponseResult<()> {
    let Some(user) = msg.from.as_ref() else {
        return Ok(());
    };

    match cmd {
        Command::Start => send_start(&bot, msg.chat.id).await?,
        Command::Getlink => {
            process_get_link(&bot, msg.chat.id, user.id, &config, &storage, &limiter).await?;
        }
    }

    Ok(())
}

pub async fn callback_handler(
    bot: Bot,
    query: CallbackQuery,
    config: Config,
    storage: Storage,
    limiter: RateLimiter,
) -> ResponseResult<()> {
    bot.answer_callback_query(query.id.clone()).await?;

    let Some(data) = query.data.as_deref() else {
        return Ok(());
    };
    let Some(message) = query.regular_message() else {
        return Ok(());
    };

    match data {
        "get_link" | "check_membership" => {
            process_get_link(
                &bot,
                message.chat.id,
                query.from.id,
                &config,
                &storage,
                &limiter,
            )
            .await?;
        }
        _ => {}
    }

    Ok(())
}

pub async fn chat_member_handler(
    _bot: Bot,
    update: ChatMemberUpdated,
    config: Config,
    storage: Storage,
) -> ResponseResult<()> {
    if !chat_matches(&update.chat, &config.target_channel) {
        return Ok(());
    }

    let joined = !update.old_chat_member.is_present() && update.new_chat_member.is_present();
    if !joined {
        return Ok(());
    }

    if let Some(invite_link) = update.invite_link {
        match storage.mark_used_by_invite(&invite_link.invite_link).await {
            Ok(true) => tracing::info!(
                user_id = update.new_chat_member.user.id.0,
                "Invite link marked as used"
            ),
            Ok(false) => {}
            Err(error) => tracing::error!(%error, "Failed to mark invite link as used"),
        }
    }

    Ok(())
}

async fn send_start(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    bot.send_message(
        chat_id,
        "Salom! Source kanalga a’zo bo‘lganingizni tekshirib, Target kanal uchun bir martalik link beraman.\n\n\
         /getlink — link olish",
    )
    .reply_markup(start_keyboard())
    .await?;
    Ok(())
}

async fn process_get_link(
    bot: &Bot,
    chat_id: ChatId,
    user_id: UserId,
    config: &Config,
    storage: &Storage,
    limiter: &RateLimiter,
) -> ResponseResult<()> {
    if !limiter
        .allow(user_id.0, Duration::from_secs(config.rate_limit_seconds))
        .await
    {
        bot.send_message(chat_id, "Biroz kuting, keyin qayta urinib ko‘ring.")
            .await?;
        return Ok(());
    }

    match membership::is_member(bot, config.source_channel.clone(), user_id).await {
        Ok(true) => {}
        Ok(false) => {
            bot.send_message(chat_id, not_member_text(config))
                .reply_markup(join_keyboard(config))
                .await?;
            return Ok(());
        }
        Err(error) => {
            tracing::error!(%error, "Failed to check source channel membership");
            bot.send_message(
                chat_id,
                "A’zolikni tekshirib bo‘lmadi. Bot Source kanalda admin ekanini tekshiring va keyinroq qayta urinib ko‘ring.",
            )
            .await?;
            return Ok(());
        }
    }

    match storage.active_link(user_id.0).await {
        Ok(Some(existing)) => {
            bot.send_message(
                chat_id,
                existing_link_text(&existing.invite_link, existing.expire_at),
            )
            .await?;
            return Ok(());
        }
        Ok(None) => {}
        Err(error) => {
            tracing::error!(%error, "Failed to read stored invite link");
        }
    }

    match invite::create_one_time_link(
        bot,
        config.target_channel.clone(),
        user_id,
        config.link_expire_seconds,
    )
    .await
    {
        Ok(link) => {
            let expire_at = link.expire_date.map(|date| date.timestamp());
            if let Err(error) = storage
                .save_link(user_id.0, &link.invite_link, expire_at)
                .await
            {
                tracing::error!(%error, "Failed to persist invite link");
            }

            bot.send_message(chat_id, new_link_text(&link.invite_link))
                .await?;
        }
        Err(error) => {
            tracing::error!(%error, "Failed to create invite link");
            bot.send_message(
                chat_id,
                "Link yaratib bo‘lmadi. Bot Target kanalda admin ekani va taklif qilish huquqi borligini tekshiring.",
            )
            .await?;
        }
    }

    Ok(())
}

fn start_keyboard() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::callback(
        "Link olish",
        "get_link",
    )]])
}

fn join_keyboard(config: &Config) -> InlineKeyboardMarkup {
    let mut rows = Vec::new();
    if let Some(url) = config.source_channel_url.as_deref() {
        if let Ok(parsed) = url.parse() {
            rows.push(vec![InlineKeyboardButton::url("Kanalga o‘tish", parsed)]);
        }
    }
    rows.push(vec![InlineKeyboardButton::callback(
        "Tekshirdim",
        "check_membership",
    )]);
    InlineKeyboardMarkup::new(rows)
}

fn not_member_text(config: &Config) -> String {
    match config.source_channel_url.as_deref() {
        Some(url) => format!("Avval Source kanalga qo‘shiling:\n{url}"),
        None => "Avval Source kanalga qo‘shiling, keyin qayta tekshiring.".to_string(),
    }
}

fn new_link_text(link: &str) -> String {
    format!("Sizning bir martalik linkingiz:\n{link}\n\nBu link faqat bir marta ishlaydi.")
}

fn existing_link_text(link: &str, expire_at: Option<i64>) -> String {
    let expiry_note = expire_at
        .and_then(|timestamp| chrono::DateTime::from_timestamp(timestamp, 0))
        .map(|date| {
            format!(
                "\nAmal qilish muddati: {} UTC",
                date.format("%Y-%m-%d %H:%M")
            )
        })
        .unwrap_or_default();

    format!(
        "Sizda hali ishlatilmagan link bor:\n{link}\n\nBu link faqat bir marta ishlaydi.{expiry_note}"
    )
}

fn chat_matches(chat: &Chat, recipient: &Recipient) -> bool {
    match recipient {
        Recipient::Id(id) => chat.id == *id,
        Recipient::ChannelUsername(username) => chat.username().is_some_and(|chat_username| {
            let expected = username.trim_start_matches('@');
            chat_username.eq_ignore_ascii_case(expected)
        }),
    }
}
