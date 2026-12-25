//! Additional Gateway dispatch payloads. Unknown fields survive in extra.
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Clone, Deserialize)]
pub struct ResumedDispatch {
    pub session_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RateLimitedDispatch {
    pub opcode: Option<i64>,
    pub retry_after: Option<f64>,
    pub meta: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicationCommandPermissionsUpdateDispatch {
    pub id: Option<String>,
    pub application_id: Option<String>,
    pub guild_id: Option<String>,
    pub permissions: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoModerationRuleCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub name: Option<String>,
    pub creator_id: Option<String>,
    pub event_type: Option<i64>,
    pub trigger_type: Option<i64>,
    pub enabled: Option<bool>,
    pub actions: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoModerationRuleUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub name: Option<String>,
    pub creator_id: Option<String>,
    pub event_type: Option<i64>,
    pub trigger_type: Option<i64>,
    pub enabled: Option<bool>,
    pub actions: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoModerationRuleDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub name: Option<String>,
    pub creator_id: Option<String>,
    pub event_type: Option<i64>,
    pub trigger_type: Option<i64>,
    pub enabled: Option<bool>,
    pub actions: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoModerationActionExecutionDispatch {
    pub guild_id: Option<String>,
    pub action: Option<Map<String, Value>>,
    pub rule_id: Option<String>,
    pub user_id: Option<String>,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
    pub content: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub name: Option<String>,
    pub parent_id: Option<String>,
    pub topic: Option<String>,
    pub position: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub name: Option<String>,
    pub parent_id: Option<String>,
    pub topic: Option<String>,
    pub position: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub name: Option<String>,
    pub parent_id: Option<String>,
    pub topic: Option<String>,
    pub position: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelInfoDispatch {
    pub guild_id: Option<String>,
    pub channels: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelPinsUpdateDispatch {
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub last_pin_timestamp: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub parent_id: Option<String>,
    pub owner_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<i64>,
    pub thread_metadata: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub parent_id: Option<String>,
    pub owner_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<i64>,
    pub thread_metadata: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub parent_id: Option<String>,
    pub owner_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<i64>,
    pub thread_metadata: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadListSyncDispatch {
    pub guild_id: Option<String>,
    pub channel_ids: Option<Vec<String>>,
    pub threads: Option<Vec<Value>>,
    pub members: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadMemberUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub user_id: Option<String>,
    pub join_timestamp: Option<String>,
    pub flags: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadMembersUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub member_count: Option<i64>,
    pub added_members: Option<Vec<Value>>,
    pub removed_member_ids: Option<Vec<String>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntitlementCreateDispatch {
    pub id: Option<String>,
    pub sku_id: Option<String>,
    pub application_id: Option<String>,
    pub user_id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub deleted: Option<bool>,
    pub consumed: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntitlementUpdateDispatch {
    pub id: Option<String>,
    pub sku_id: Option<String>,
    pub application_id: Option<String>,
    pub user_id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub deleted: Option<bool>,
    pub consumed: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntitlementDeleteDispatch {
    pub id: Option<String>,
    pub sku_id: Option<String>,
    pub application_id: Option<String>,
    pub user_id: Option<String>,
    pub guild_id: Option<String>,
    pub r#type: Option<i64>,
    pub deleted: Option<bool>,
    pub consumed: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildUpdateDispatch {
    pub id: Option<String>,
    pub name: Option<String>,
    pub owner_id: Option<String>,
    pub icon: Option<String>,
    pub roles: Option<Vec<Value>>,
    pub channels: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildDeleteDispatch {
    pub id: Option<String>,
    pub unavailable: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildAuditLogEntryCreateDispatch {
    pub guild_id: Option<String>,
    pub id: Option<String>,
    pub action_type: Option<i64>,
    pub user_id: Option<String>,
    pub target_id: Option<String>,
    pub reason: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildBanAddDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildBanRemoveDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildEmojisUpdateDispatch {
    pub guild_id: Option<String>,
    pub emojis: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildStickersUpdateDispatch {
    pub guild_id: Option<String>,
    pub stickers: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildIntegrationsUpdateDispatch {
    pub guild_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMemberAddDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    pub nick: Option<String>,
    pub roles: Option<Vec<String>>,
    pub joined_at: Option<String>,
    pub pending: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMemberRemoveDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMemberUpdateDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    pub nick: Option<String>,
    pub roles: Option<Vec<String>>,
    pub joined_at: Option<String>,
    pub pending: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMembersChunkDispatch {
    pub guild_id: Option<String>,
    pub members: Option<Vec<Value>>,
    pub chunk_index: Option<i64>,
    pub chunk_count: Option<i64>,
    pub nonce: Option<String>,
    pub not_found: Option<Vec<String>>,
    pub presences: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildRoleCreateDispatch {
    pub guild_id: Option<String>,
    pub role: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildRoleUpdateDispatch {
    pub guild_id: Option<String>,
    pub role: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildRoleDeleteDispatch {
    pub guild_id: Option<String>,
    pub role_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildScheduledEventCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub name: Option<String>,
    pub status: Option<i64>,
    pub scheduled_start_time: Option<String>,
    pub scheduled_end_time: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildScheduledEventUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub name: Option<String>,
    pub status: Option<i64>,
    pub scheduled_start_time: Option<String>,
    pub scheduled_end_time: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildScheduledEventDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub name: Option<String>,
    pub status: Option<i64>,
    pub scheduled_start_time: Option<String>,
    pub scheduled_end_time: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildScheduledEventUserAddDispatch {
    pub guild_scheduled_event_id: Option<String>,
    pub guild_id: Option<String>,
    pub user_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildScheduledEventUserRemoveDispatch {
    pub guild_scheduled_event_id: Option<String>,
    pub guild_id: Option<String>,
    pub user_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildSoundboardSoundCreateDispatch {
    pub guild_id: Option<String>,
    pub sound_id: Option<String>,
    pub name: Option<String>,
    pub volume: Option<f64>,
    pub emoji_id: Option<String>,
    pub emoji_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildSoundboardSoundUpdateDispatch {
    pub guild_id: Option<String>,
    pub sound_id: Option<String>,
    pub name: Option<String>,
    pub volume: Option<f64>,
    pub emoji_id: Option<String>,
    pub emoji_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildSoundboardSoundDeleteDispatch {
    pub guild_id: Option<String>,
    pub sound_id: Option<String>,
    pub name: Option<String>,
    pub volume: Option<f64>,
    pub emoji_id: Option<String>,
    pub emoji_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildSoundboardSoundsUpdateDispatch {
    pub guild_id: Option<String>,
    pub soundboard_sounds: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SoundboardSoundsDispatch {
    pub guild_id: Option<String>,
    pub soundboard_sounds: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct IntegrationCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub application_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub enabled: Option<bool>,
    pub account: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct IntegrationUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub application_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub enabled: Option<bool>,
    pub account: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct IntegrationDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub application_id: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub enabled: Option<bool>,
    pub account: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteCreateDispatch {
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub code: Option<String>,
    pub inviter: Option<Map<String, Value>>,
    pub max_age: Option<i64>,
    pub max_uses: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteDeleteDispatch {
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub code: Option<String>,
    pub inviter: Option<Map<String, Value>>,
    pub max_age: Option<i64>,
    pub max_uses: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PresenceUpdateDispatch {
    pub guild_id: Option<String>,
    pub user: Option<Map<String, Value>>,
    pub status: Option<String>,
    pub activities: Option<Vec<Value>>,
    pub client_status: Option<Map<String, Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageInstanceCreateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub topic: Option<String>,
    pub privacy_level: Option<i64>,
    pub guild_scheduled_event_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageInstanceUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub topic: Option<String>,
    pub privacy_level: Option<i64>,
    pub guild_scheduled_event_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageInstanceDeleteDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub topic: Option<String>,
    pub privacy_level: Option<i64>,
    pub guild_scheduled_event_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubscriptionCreateDispatch {
    pub id: Option<String>,
    pub user_id: Option<String>,
    pub sku_ids: Option<Vec<String>>,
    pub entitlement_ids: Option<Vec<String>>,
    pub status: Option<i64>,
    pub current_period_start: Option<String>,
    pub current_period_end: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubscriptionUpdateDispatch {
    pub id: Option<String>,
    pub user_id: Option<String>,
    pub sku_ids: Option<Vec<String>>,
    pub entitlement_ids: Option<Vec<String>>,
    pub status: Option<i64>,
    pub current_period_start: Option<String>,
    pub current_period_end: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubscriptionDeleteDispatch {
    pub id: Option<String>,
    pub user_id: Option<String>,
    pub sku_ids: Option<Vec<String>>,
    pub entitlement_ids: Option<Vec<String>>,
    pub status: Option<i64>,
    pub current_period_start: Option<String>,
    pub current_period_end: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserUpdateDispatch {
    pub id: Option<String>,
    pub username: Option<String>,
    pub global_name: Option<String>,
    pub avatar: Option<String>,
    pub bot: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceChannelStartTimeUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub voice_start_time: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceChannelStatusUpdateDispatch {
    pub id: Option<String>,
    pub guild_id: Option<String>,
    pub status: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebhooksUpdateDispatch {
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
