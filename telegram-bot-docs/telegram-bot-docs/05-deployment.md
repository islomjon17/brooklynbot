# Deployment va ishga tushirish

## 1. Binary yig‘ish

```bash
cargo build --release
```

Binary joyi: `target/release/telegram-invite-bot`

## 2. Systemd service (Linux)

`/etc/systemd/system/telegram-invite-bot.service`:

```ini
[Unit]
Description=Telegram One-Time Invite Bot
After=network.target

[Service]
Type=simple
User=botuser
WorkingDirectory=/opt/telegram-invite-bot
EnvironmentFile=/opt/telegram-invite-bot/.env
ExecStart=/opt/telegram-invite-bot/telegram-invite-bot
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

Keyin:

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now telegram-invite-bot
sudo systemctl status telegram-invite-bot
```

## 3. Docker (ixtiyoriy)

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/telegram-invite-bot /usr/local/bin/
CMD ["telegram-invite-bot"]
```

## 4. Long polling vs Webhook

- **Long polling** (default): Oddiy, HTTPS kerak emas. Kichik va o‘rta yuklama uchun yetarli.
- **Webhook**: Katta yuklama uchun yaxshiroq. Public HTTPS endpoint kerak.

## 5. Monitoring

Loglarni ko‘rish:

```bash
journalctl -u telegram-invite-bot -f
```

## 6. Xavfsizlik

- `.env` faylni hech qachon Git’ga qo‘ymang.
- Bot tokenini faqat environment orqali bering.
- Kerak bo‘lsa, rate limiting qo‘shing (bir foydalanuvchi uchun bir necha daqiqada bitta link).
