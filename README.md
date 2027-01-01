# Telegram Invite Bot

Rust + teloxide bot that checks Source Channel membership and issues a one-time invite link for a Target Channel. Link usage is stored in Turso (libSQL).

Rust + teloxide bot: Source kanal a’zoligini tekshiradi va Target kanal uchun bir martalik invite link beradi. Linklar Turso (libSQL) da saqlanadi.

## Features / Imkoniyatlar

- `/start`, `/getlink`, and inline buttons
- Source membership check via `getChatMember`
- One-time Target invite via `createChatInviteLink` (`member_limit = 1`)
- One active unused link per user in Turso
- `chat_member` updates mark a link as used
- Rate limiting, structured logging, healthcheck, graceful shutdown
- Admin-only paid mode: `/paid_on`, `/paid_off`, `/set_price`, `/set_admin`, `/settings`

## Requirements / Talablar

- Latest stable Rust
- Bot must be admin in both channels
- Target channel: `can_invite_users` must be enabled
- Turso database URL and auth token

## Environment variables

Copy the example file and fill in real values. Never commit `.env`.

```bash
cp .env.example .env
```

| Variable | Required | Description |
|----------|----------|-------------|
| `BOT_TOKEN` | yes | Token from [@BotFather](https://t.me/BotFather) |
| `SOURCE_CHANNEL_ID` | yes | `@username` or `-100...` ID of the channel users must join |
| `TARGET_CHANNEL_ID` | yes | `@username` or `-100...` ID of the channel that receives one-time links |
| `TURSO_DATABASE_URL` | yes | Turso database URL (`libsql://...`) |
| `TURSO_AUTH_TOKEN` | yes | Turso auth token |
| `RUST_LOG` | no | Log filter, default `info` |
| `SOURCE_CHANNEL_URL` | no | Public join URL shown to users who are not members |
| `LINK_EXPIRE_SECONDS` | no | Optional invite expiry in seconds |
| `RATE_LIMIT_SECONDS` | no | Per-user cooldown, default `5` |
| `HEALTH_PORT` | no | Healthcheck port, default `8080` |
| `ADMIN_IDS` | no | Comma-separated Telegram user IDs allowed to run admin commands |

## Local run / Lokal ishga tushirish

```bash
cp .env.example .env
# edit .env
cargo run --release
```

Useful commands:

```bash
make build
make run
make test
make docker-up
```

On Windows PowerShell:

```powershell
copy .env.example .env
cargo run --release
```

Healthcheck:

```bash
curl http://127.0.0.1:8080/health
```

## Docker

```bash
cp .env.example .env
docker compose up -d --build
docker compose ps
```

The container runs as a non-root user and exposes `/health` on port `8080`.

## Fly.io

The bot uses Telegram long polling, so it does not need a webhook. Fly.io only needs the HTTP health endpoint on port `8080`. Machines stay running (`auto_stop_machines = "off"`).

Set secrets, then deploy:

```bash
fly secrets set \
  BOT_TOKEN=... \
  SOURCE_CHANNEL_ID=... \
  TARGET_CHANNEL_ID=... \
  TURSO_DATABASE_URL=... \
  TURSO_AUTH_TOKEN=... \
  ADMIN_IDS=123456789
fly deploy
```

Do not put tokens in `fly.toml`. Check health at `https://brooklynbot.fly.dev/health`.

Fly.io: bot long polling ishlatadi, webhook kerak emas. Secretlarni `fly secrets set` bilan bering, keyin `fly deploy` qiling.

## Server deployment / Serverga joylash

1. Install Rust, or copy a prebuilt release binary.
2. Create `/opt/telegram-invite-bot/.env` with production secrets.
3. Run the deploy script on Linux:

```bash
chmod +x deploy/deploy.sh
./deploy/deploy.sh
```

Manual systemd setup:

```bash
sudo cp deploy/bot.service /etc/systemd/system/bot.service
sudo systemctl daemon-reload
sudo systemctl enable --now bot.service
sudo journalctl -u bot.service -f
```

The service reads environment variables from `/opt/telegram-invite-bot/.env`.

## GitHub Actions

Pushes and pull requests run formatting, Clippy, tests, and a release build on Ubuntu.

## Commands / Buyruqlar

| Command | Action |
|---------|--------|
| `/start` | Start the bot |
| `/getlink` | Request a one-time invite link |
| `/paid_on` | Admin: enable paid mode and skip the bonus-channel check |
| `/paid_off` | Admin: disable paid mode and restore the bonus-channel check |
| `/set_price 50000` | Admin: set the joining price |
| `/set_admin @username` | Admin: set the username shown to users |
| `/settings` | Admin: show paid mode, price, admin, and bonus check |

## Notes / Eslatmalar

- A one-time link expires after the first successful join.
- If a user forwards the link, the first person who opens it can join.
- Keep `BOT_TOKEN` and `TURSO_AUTH_TOKEN` out of Git.
- When paid mode is on, the bot does not check Source Channel membership and does not issue invite links.
- Paid-mode settings are stored in Turso and survive restarts.

## License

MIT
