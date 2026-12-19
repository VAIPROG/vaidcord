//! Gateway reaction payloads and REST pagination.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ReactionEmoji {
    pub id: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub animated: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Reaction {
    pub user_id: String,
    pub channel_id: String,
    pub message_id: String,
    pub guild_id: Option<String>,
    pub message_author_id: Option<String>,
    pub emoji: ReactionEmoji,
    #[serde(default)]
    pub burst: bool,
    #[serde(rename = "type", default)]
    pub kind: u8,
    #[serde(default)]
    pub burst_colors: Vec<String>,
}

impl Reaction {
    pub fn is_super(&self) -> bool {
        self.burst || self.kind == 1
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReactionClear {
    pub channel_id: String,
    pub message_id: String,
    pub guild_id: Option<String>,
    /// Absent when all emoji were cleared.
    pub emoji: Option<ReactionEmoji>,
}

/// Match Unicode by exact spelling or a custom emoji by snowflake.
#[derive(Debug, Clone)]
pub struct ReactionFilter {
    emoji: String,
    custom: bool,
    burst: Option<bool>,
}

impl From<&str> for ReactionFilter {
    fn from(value: &str) -> Self {
        Self {
            emoji: value.into(),
            custom: false,
            burst: None,
        }
    }
}
impl From<u64> for ReactionFilter {
    fn from(value: u64) -> Self {
        Self {
            emoji: value.to_string(),
            custom: true,
            burst: None,
        }
    }
}
impl ReactionFilter {
    pub fn normal(mut self) -> Self {
        self.burst = Some(false);
        self
    }
    pub fn super_only(mut self) -> Self {
        self.burst = Some(true);
        self
    }
    pub(crate) fn matches(&self, r: &Reaction) -> bool {
        let key = if self.custom {
            &r.emoji.id
        } else if r.emoji.id.is_none() {
            &r.emoji.name
        } else {
            return false;
        };
        key.as_ref() == Some(&self.emoji) && self.burst.is_none_or(|b| b == r.is_super())
    }
}

/// Discord defaults to 25 users with normal reactions.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReactionQuery {
    pub after: Option<u64>,
    pub limit: Option<u8>,
    pub super_only: bool,
}
