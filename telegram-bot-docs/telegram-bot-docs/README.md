# Telegram One-Time Invite Link Bot — To‘liq hujjatlar

Bu papka ichida Telegram botini **Rust** da yozish uchun to‘liq texnik hujjatlar joylashgan.

## Fayllar

| Fayl | Mazmuni |
|------|---------|
| `01-overview.md` | Umumiy tavsif va oqim |
| `02-setup.md` | Bot yaratish, admin huquqlari, environment |
| `03-architecture.md` | Arxitektura va diagramma |
| `04-implementation.md` | To‘liq Rust kod (config, membership, invite, handlers, main) |
| `05-deployment.md` | Binary, systemd, Docker |
| `06-advanced.md` | Qo‘shimcha imkoniyatlar (DB, tugmalar, chat_member) |

## Qanday foydalanish

1. Ushbu ZIP ni oching.
2. Barcha `.md` fayllarni o‘qing yoki AI agentga bering.
3. AI agentga shunday deb ayting:

> Ushbu hujjatlar asosida to‘liq ishlaydigan Telegram botini Rust + teloxide da yoz. 
> Loyiha strukturasini, Cargo.toml ni va barcha fayllarni to‘liq yarat.

## Asosiy xususiyatlar

- Source kanal a’zoligini tekshiradi (`getChatMember`)
- Target kanal uchun **bir martalik** link yaratadi (`member_limit = 1`)
- Foydalanuvchi qo‘shilgach link avtomatik eskiradi
- Juda yengil (Rust)
- Environment orqali sozlanadi

---

**Muallif:** AI yordamida tayyorlangan spetsifikatsiya  
**Sana:** 2026
