use chrono::{Duration, Utc};
use teloxide::prelude::*;
use teloxide::types::{ChatInviteLink, Recipient};

pub async fn create_one_time_link(
    bot: &Bot,
    target_channel: Recipient,
    user_id: UserId,
    expire_seconds: Option<i64>,
) -> Result<ChatInviteLink, teloxide::RequestError> {
    let mut request = bot
        .create_chat_invite_link(target_channel)
        .member_limit(1)
        .name(invite_name(user_id));

    if let Some(secs) = expire_seconds {
        let expire_at = Utc::now() + Duration::seconds(secs);
        request = request.expire_date(expire_at);
    }

    request.await
}

fn invite_name(user_id: UserId) -> String {
    let name = format!("user_{}", user_id.0);
    name.chars().take(32).collect()
}
