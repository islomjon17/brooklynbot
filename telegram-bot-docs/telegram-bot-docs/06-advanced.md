# Qo‘shimcha imkoniyatlar va yaxshilashlar

## 1. Bir foydalanuvchiga bitta aktiv link

SQLite yordamida har bir foydalanuvchiga faqat bitta ishlatilmagan link berish:

```sql
CREATE TABLE links (
    user_id INTEGER PRIMARY KEY,
    invite_link TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    used INTEGER DEFAULT 0
);
```

Link yaratishdan oldin bazani tekshiring. Agar aktiv link bo‘lsa, eski linkni qayta yuboring.

## 2. chat_member update orqali kuzatish

`main.rs` da:

```rust
let handler = dptree::entry()
    .branch(Update::filter_message().filter_command::<Command>().endpoint(command_handler))
    .branch(Update::filter_chat_member().endpoint(on_chat_member));
```

`on_chat_member` ichida `invite_link` maydonini tekshirib, qaysi link ishlatilganini belgilash mumkin.

## 3. Tugmalar (Inline Keyboard)

`/start` da tugma qo‘shish:

```rust
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

let keyboard = InlineKeyboardMarkup::new(vec![
    vec![InlineKeyboardButton::callback("Link olish", "get_link")],
]);

bot.send_message(msg.chat.id, "Xush kelibsiz!")
    .reply_markup(keyboard)
    .await?;
```

Callback query handler qo‘shish kerak.

## 4. Xatoliklar bilan ishlash

- Bot admin emas bo‘lsa → foydalanuvchiga tushunarli xabar.
- Rate limit → qayta urinish yoki foydalanuvchiga “biroz kuting” deb aytish.
- Link yaratishda xato → log yozish va foydalanuvchiga xabar berish.

## 5. Ko‘p tilli xabarlar

Xabarlarni alohida faylga chiqarib, o‘zbek va ingliz tilida qilish mumkin.

---

Bu hujjatlar to‘liq ishlaydigan botni yozish uchun yetarli. Kerak bo‘lsa, AI agentga ushbu papkani berib, “shu hujjatlar asosida to‘liq loyihani yoz” deb aytishingiz mumkin.
