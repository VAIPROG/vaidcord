//! Gateway updates that do not require a cache or a voice connection.
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceStateUpdate {
    pub guild_id: Option<String>,
    pub user_id: String,
    // Discord sends an explicit null on leave. Reject a missing channel key.
    #[serde(deserialize_with = "voice_channel")]
    pub channel_id: Option<String>,
    pub session_id: String,
    pub deaf: bool,
    pub mute: bool,
    pub self_deaf: bool,
    pub self_mute: bool,
    #[serde(default)]
    pub self_stream: bool,
    #[serde(default)]
    pub self_video: bool,
    pub suppress: bool,
    pub request_to_speak_timestamp: Option<String>,
}
fn voice_channel<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    let channel = Option::<String>::deserialize(input)?;
    if let Some(id) = &channel
        && (id.starts_with('0') || id.starts_with('+') || id.parse::<u64>().is_err())
    {
        return Err(serde::de::Error::custom("invalid voice channel ID"));
    }
    Ok(channel)
}

impl VoiceStateUpdate {
    pub fn left(&self) -> bool {
        self.channel_id.is_none()
    }
    pub fn is_muted(&self) -> bool {
        self.mute || self.self_mute
    }
    pub fn is_deafened(&self) -> bool {
        self.deaf || self.self_deaf
    }
}

#[derive(Clone, Deserialize)]
pub struct VoiceServerUpdate {
    pub guild_id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub endpoint: Option<String>,
    pub token: String,
}
impl std::fmt::Debug for VoiceServerUpdate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceServerUpdate")
            .field("guild_id", &self.guild_id)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceChannelEffect {
    pub guild_id: String,
    pub channel_id: String,
    pub user_id: String,
    pub emoji: Option<crate::ReactionEmoji>,
    pub animation_type: Option<u8>,
    pub animation_id: Option<u64>,
    #[serde(default, deserialize_with = "sound_id")]
    pub sound_id: Option<String>,
    pub sound_volume: Option<f64>,
}

fn sound_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    match Value::deserialize(d)? {
        Value::Null => Ok(None),
        Value::String(id) => Ok(Some(id)),
        Value::Number(id) if id.is_u64() => Ok(Some(id.to_string())),
        _ => Err(serde::de::Error::custom("invalid sound id")),
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TypingStart {
    pub guild_id: Option<String>,
    pub channel_id: String,
    pub user_id: String,
    pub timestamp: u64,
}

/// Partial edits often contain only embeds. Preserve explicit nulls and
/// unknown fields instead of overwriting cached values with defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct MessagePatch {
    pub id: String,
    pub channel_id: String,
    pub guild_id: Option<String>,
    #[serde(flatten)]
    pub fields: serde_json::Map<String, Value>,
}
impl MessagePatch {
    pub fn content(&self) -> Option<&str> {
        self.fields.get("content")?.as_str()
    }
    pub fn changed(&self, name: &str) -> bool {
        self.fields.contains_key(name)
    }
}

/// A vote inside a Discord poll. Answer IDs are scoped to the message.
#[derive(Debug, Clone, Deserialize)]
pub struct PollVote {
    pub guild_id: Option<String>,
    pub channel_id: String,
    pub message_id: String,
    pub user_id: String,
    pub answer_id: u32,
}
