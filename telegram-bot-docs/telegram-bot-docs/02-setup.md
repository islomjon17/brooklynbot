# Talablar va sozlash

## 1. Botni yaratish

1. Telegramda [@BotFather](https://t.me/BotFather) ga yozing.
2. `/newbot` buyrug‘ini yuboring.
3. Bot nomi va username ni kiriting.
4. Token ni oling (masalan: `123456789:AAF...`).

## 2. Botni kanallarga admin qilish

### Source Channel (tekshiriladigan kanal)
- Botni admin qiling.
- A’zolikni o‘qish uchun yetarli huquq bering (tavsiya: to‘liq admin).

### Target Channel (link beriladigan kanal)
- Botni admin qiling.
- **Majburiy**: `can_invite_users` (Foydalanuvchilarni taklif qilish) huquqini yoqing.

## 3. Environment variables

`.env` fayl yarating:

```env
BOT_TOKEN=your_bot_token_here
SOURCE_CHANNEL_ID=@source_channel_username
# yoki
SOURCE_CHANNEL_ID=-1001234567890

TARGET_CHANNEL_ID=@target_channel_username
# yoki
TARGET_CHANNEL_ID=-1009876543210

# Ixtiyoriy: linkning vaqt bo‘yicha eskirishi (sekundda)
LINK_EXPIRE_SECONDS=7200
```

## 4. Kerakli Rust crate’lar

```toml
[dependencies]
teloxide = { version = "0.13", features = ["macros", "auto-send"] }
tokio = { version = "1", features = ["full"] }
dotenvy = "0.15"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
serde = { version = "1.0", features = ["derive"] }
chrono = "0.4"
```

## 5. Loyiha yaratish

```bash
cargo new telegram-invite-bot
cd telegram-invite-bot
# Cargo.toml ga yuqoridagi dependency’larni qo‘shing
```
