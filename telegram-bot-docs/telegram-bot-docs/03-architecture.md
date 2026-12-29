# Arxitektura

## Umumiy tuzilma

```
main.rs
├── config.rs          # Environment o‘qish
├── membership.rs      # Source kanal a’zolikni tekshirish
├── invite.rs          # Target kanal uchun link yaratish
├── handlers.rs        # /start va asosiy logika
└── main.rs            # Bot ishga tushirish
```

## Asosiy oqim diagrammasi

```
User
  │
  ▼
/start yoki "Get Link" tugmasi
  │
  ▼
getChatMember(SOURCE_CHANNEL)
  │
  ├─ status = left / kicked → "Avval Source kanalga qo‘shiling"
  │
  └─ status = member / admin / creator
         │
         ▼
    createChatInviteLink(
        chat_id = TARGET_CHANNEL,
        member_limit = 1,
        name = "user_{id}",
        expire_date = optional
    )
         │
         ▼
    Foydalanuvchiga link yuboriladi
         │
         ▼
    Birinchi qo‘shilgan odamdan keyin link avtomatik eskiradi
```

## Ma’lumotlar oqimi

- **Stateless** rejim (oddiy): Har safar yangi link yaratiladi. Eng oddiy variant.
- **Stateful** rejim (tavsiya etiladi): SQLite yoki in-memory + persistence orqali foydalanuvchiga allaqachon berilgan aktiv link bor-yo‘qligini tekshirish.

## Update turlari

- Oddiy holat: faqat `message` va `callback_query`.
- Kuzatish kerak bo‘lsa: `allowed_updates` ga `"chat_member"` qo‘shiladi.
