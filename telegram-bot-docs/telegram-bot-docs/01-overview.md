# Telegram One-Time Invite Link Bot

**Til:** Rust  
**Maqsad:** Foydalanuvchi Source kanalga a’zo bo‘lganini tekshiradi. Agar a’zo bo‘lsa, Target kanal uchun **bir martalik** (`member_limit = 1`) maxsus invite link generatsiya qiladi. Foydalanuvchi qo‘shilgandan keyin link avtomatik eskiradi.

## Asosiy oqim

1. Foydalanuvchi botga `/start` yoki tugma bosadi.
2. Bot `getChatMember` orqali Source kanalda a’zolikni tekshiradi.
3. Agar a’zo bo‘lmasa → Source kanalga qo‘shilishni so‘raydi.
4. Agar a’zo bo‘lsa → Target kanal uchun `member_limit=1` bilan yangi invite link yaratadi va yuboradi.
5. Birinchi odam link orqali qo‘shilgach, link avtomatik ishlamay qoladi.

## Nima uchun Rust?

- Juda kam xotira ishlatadi (idle holatda 10–20 MB).
- Tez ishlaydi.
- Bitta static binary chiqadi.
- Server resurslarini kamaytiradi.

## Asosiy Telegram API metodlari

| Vazifa                  | Metod                    |
|-------------------------|--------------------------|
| A’zolikni tekshirish    | `getChatMember`          |
| Bir martalik link yaratish | `createChatInviteLink` (member_limit=1) |
| (Ixtiyoriy) qo‘shilishni kuzatish | `chat_member` update |

## Talablar

- Bot ikkala kanalda **admin** bo‘lishi kerak.
- Target kanalda botda `can_invite_users` huquqi bo‘lishi shart.
- `BOT_TOKEN`, `SOURCE_CHANNEL_ID`, `TARGET_CHANNEL_ID` environment variable orqali beriladi.
