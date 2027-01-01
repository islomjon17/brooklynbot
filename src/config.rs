use std::collections::HashSet;
use std::env;
use std::fmt;

use teloxide::types::{ChatId, Recipient};

#[derive(Clone)]
pub struct Config {
    pub bot_token: String,
    pub source_channel: Recipient,
    pub target_channel: Recipient,
    pub source_channel_url: Option<String>,
    pub link_expire_seconds: Option<i64>,
    pub turso_database_url: String,
    pub turso_auth_token: String,
    pub rate_limit_seconds: u64,
    pub health_port: u16,
    pub admin_ids: HashSet<u64>,
}

impl Config {
    pub fn is_admin(&self, user_id: u64) -> bool {
        self.admin_ids.contains(&user_id)
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Missing(&'static str),
    Invalid(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(f, "{name} is required"),
            Self::Invalid(name) => write!(f, "{name} is invalid"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("bot_token", &"<redacted>")
            .field("source_channel", &self.source_channel)
            .field("target_channel", &self.target_channel)
            .field("source_channel_url", &self.source_channel_url)
            .field("link_expire_seconds", &self.link_expire_seconds)
            .field("turso_database_url", &self.turso_database_url)
            .field("turso_auth_token", &"<redacted>")
            .field("rate_limit_seconds", &self.rate_limit_seconds)
            .field("health_port", &self.health_port)
            .field("admin_ids", &self.admin_ids)
            .finish()
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        load_env();

        let source_raw = required_var("SOURCE_CHANNEL_ID")?;
        let target_raw = required_var("TARGET_CHANNEL_ID")?;
        let source_channel = parse_recipient(&source_raw);
        let target_channel = parse_recipient(&target_raw);

        Ok(Self {
            bot_token: required_var("BOT_TOKEN")?,
            source_channel_url: env::var("SOURCE_CHANNEL_URL")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| default_channel_url(&source_raw, &source_channel)),
            source_channel,
            target_channel,
            link_expire_seconds: optional_parse("LINK_EXPIRE_SECONDS")?
                .filter(|seconds| *seconds > 0),
            turso_database_url: required_var("TURSO_DATABASE_URL")?,
            turso_auth_token: required_var("TURSO_AUTH_TOKEN")?,
            rate_limit_seconds: optional_parse("RATE_LIMIT_SECONDS")?.unwrap_or(5),
            health_port: optional_parse("HEALTH_PORT")?.unwrap_or(8080),
            admin_ids: parse_admin_ids(env::var("ADMIN_IDS").ok().as_deref())?,
        })
    }
}

pub fn parse_admin_ids(raw: Option<&str>) -> Result<HashSet<u64>, ConfigError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(HashSet::new());
    };

    let mut ids = HashSet::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let id = part
            .parse::<u64>()
            .map_err(|_| ConfigError::Invalid("ADMIN_IDS"))?;
        ids.insert(id);
    }
    Ok(ids)
}

pub fn load_env() {
    // Process env wins, so Docker/systemd values are not overwritten by a local file.
    dotenvy::dotenv().ok();
}

pub fn parse_recipient(value: &str) -> Recipient {
    let trimmed = value.trim();
    if let Ok(id) = trimmed.parse::<i64>() {
        Recipient::Id(ChatId(id))
    } else if trimmed.starts_with('@') {
        Recipient::ChannelUsername(trimmed.to_string())
    } else {
        Recipient::ChannelUsername(format!("@{trimmed}"))
    }
}

fn default_channel_url(raw: &str, recipient: &Recipient) -> Option<String> {
    match recipient {
        Recipient::ChannelUsername(username) => {
            Some(format!("https://t.me/{}", username.trim_start_matches('@')))
        }
        Recipient::Id(_) => {
            let trimmed = raw.trim();
            if trimmed.starts_with('@') {
                Some(format!("https://t.me/{}", trimmed.trim_start_matches('@')))
            } else {
                None
            }
        }
    }
}

fn required_var(name: &'static str) -> Result<String, ConfigError> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or(ConfigError::Missing(name))
}

fn optional_parse<T>(name: &'static str) -> Result<Option<T>, ConfigError>
where
    T: std::str::FromStr,
{
    match env::var(name) {
        Ok(value) if value.trim().is_empty() => Ok(None),
        Ok(value) => value
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| ConfigError::Invalid(name)),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_chat_id() {
        assert_eq!(
            parse_recipient("-1001234567890"),
            Recipient::Id(ChatId(-1001234567890))
        );
    }

    #[test]
    fn parses_username_with_and_without_at() {
        assert_eq!(
            parse_recipient("@brooklyn"),
            Recipient::ChannelUsername("@brooklyn".into())
        );
        assert_eq!(
            parse_recipient("brooklyn"),
            Recipient::ChannelUsername("@brooklyn".into())
        );
    }

    #[test]
    fn parses_admin_ids() {
        let ids = parse_admin_ids(Some(" 11, 22,11 ")).unwrap();
        assert!(ids.contains(&11));
        assert!(ids.contains(&22));
        assert_eq!(ids.len(), 2);
        assert!(parse_admin_ids(None).unwrap().is_empty());
        assert!(parse_admin_ids(Some("abc")).is_err());
    }
}
