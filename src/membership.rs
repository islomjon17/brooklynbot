use teloxide::prelude::*;
use teloxide::types::Recipient;

pub async fn is_member(
    bot: &Bot,
    channel: Recipient,
    user_id: UserId,
) -> Result<bool, teloxide::RequestError> {
    let member = bot.get_chat_member(channel, user_id).await?;
    Ok(member.is_present())
}
