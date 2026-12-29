# To‘liq implementatsiya qo‘llanmasi (Rust + teloxide)

## 1. config.rs

```rust
use std::env;

#[derive(Clone)]
pub struct Config {
    pub bot_token: String,
    pub source_channel: String,
    pub target_channel: String,
    pub link_expire_seconds: Option<i64>,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            bot_token: env::var("BOT_TOKEN").expect("BOT_TOKEN is required"),
            source_channel: env::var("SOURCE_CHANNEL_ID").expect("SOURCE_CHANNEL_ID is required"),
            target_channel: env::var("TARGET_CHANNEL_ID").expect("TARGET_CHANNEL_ID is required"),
            link_expire_seconds: env::var("LINK_EXPIRE_SECONDS")
                .ok()
                .and_then(|s| s.parse().ok()),
        }
    }
}
```

## 2. membership.rs

```rust
use teloxide::prelude::*;
use teloxide::types::ChatMemberStatus;

pub async fn is_member(
    bot: &Bot,
    channel_id: &str,
    user_id: UserId,
) -> Result<bool, teloxide::RequestError> {
    let member = bot.get_chat_member(channel_id.to_string(), user_id).await?;

    Ok(matches!(
        member.status(),
        ChatMemberStatus::Member
            | ChatMemberStatus::Administrator
            | ChatMemberStatus::Owner
    ))
}
```

## 3. invite.rs

```rust
use chrono::{Duration, Utc};
use teloxide::prelude::*;
use teloxide::types::ChatInviteLink;

pub async fn create_one_time_link(
    bot: &Bot,
    target_channel: &str,
    user_id: UserId,
    expire_seconds: Option<i64>,
) -> Result<ChatInviteLink, teloxide::RequestError> {
    let mut request = bot
        .create_chat_invite_link(target_channel.to_string())
        .member_limit(1)
        .name(format!("user_{}", user_id.0));

    if let Some(secs) = expire_seconds {
        let expire_at = Utc::now() + Duration::seconds(secs);
        request = request.expire_date(expire_at);
    }

    request.await
}
```

## 4. handlers.rs

```rust
use teloxide::prelude::*;
use teloxide::utils::command::BotCommands;
use crate::{config::Config, membership, invite};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Buyruqlar:")]
enum Command {
    #[command(description = "Botni ishga tushirish")]
    Start,
    #[command(description = "Target kanal uchun bir martalik link olish")]
    Getlink,
}

pub async fn command_handler(
    bot: Bot,
    msg: Message,
    cmd: Command,
    config: Config,
) -> ResponseResult<()> {
    let user_id = msg.from().unwrap().id;

    match cmd {
        Command::Start => {
            bot.send_message(
                msg.chat.id,
                "Salom! Source kanalga a’zo bo‘lganingizni tekshirib, Target kanal uchun bir martalik link beraman.\n\n/getlink — link olish",
            )
            .await?;
        }
        Command::Getlink => {
            let is_member = membership::is_member(&bot, &config.source_channel, user_id).await?;

            if !is_member {
                bot.send_message(
                    msg.chat.id,
                    format!(
                        "Avval Source kanalga qo‘shiling:\nhttps://t.me/{}",
                        config.source_channel.trim_start_matches('@')
                    ),
                )
                .await?;
                return Ok(());
            }

            let link = invite::create_one_time_link(
                &bot,
                &config.target_channel,
                user_id,
                config.link_expire_seconds,
            )
            .await?;

            bot.send_message(
                msg.chat.id,
                format!(
                    "Sizning bir martalik linkingiz:\n{}\n\nBu link faqat bir marta ishlaydi.",
                    link.invite_link
                ),
            )
            .await?;
        }
    }

    Ok(())
}
```

## 5. main.rs

```rust
mod config;
mod membership;
mod invite;
mod handlers;

use config::Config;
use handlers::{command_handler, Command};
use teloxide::prelude::*;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let config = Config::from_env();
    let bot = Bot::new(&config.bot_token);

    let handler = Update::filter_message()
        .filter_command::<Command>()
        .endpoint(command_handler);

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![config])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}
```

## Ishga tushirish

```bash
cargo run --release
```

## Muhim eslatmalar

- `member_limit = 1` qo‘yilgani uchun link **birinchi** bosgan odamdan keyin eskiradi.
- Agar foydalanuvchi linkni boshqaga yuborsa, boshqa odam qo‘shilishi mumkin.
- Bot ikkala kanalda admin bo‘lishi shart.
- `getChatMember` ishonchli ishlashi uchun bot Source kanalda admin bo‘lishi kerak.
