//! Typed gateway events dispatched through routers and middleware.

pub mod dispatch;
use serde_json::Value;

use crate::models::{DeletedMessage, Guild, Interaction, Message, Ready};

/// Discriminant of an [`Event`], used for route matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EventKind {
    Resumed,
    RateLimited,
    ApplicationCommandPermissionsUpdate,
    AutoModerationRuleCreate,
    AutoModerationRuleUpdate,
    AutoModerationRuleDelete,
    AutoModerationActionExecution,
    ChannelCreate,
    ChannelUpdate,
    ChannelDelete,
    ChannelInfo,
    ChannelPinsUpdate,
    ThreadCreate,
    ThreadUpdate,
    ThreadDelete,
    ThreadListSync,
    ThreadMemberUpdate,
    ThreadMembersUpdate,
    EntitlementCreate,
    EntitlementUpdate,
    EntitlementDelete,
    GuildUpdate,
    GuildDelete,
    GuildAuditLogEntryCreate,
    GuildBanAdd,
    GuildBanRemove,
    GuildEmojisUpdate,
    GuildStickersUpdate,
    GuildIntegrationsUpdate,
    GuildMemberAdd,
    GuildMemberRemove,
    GuildMemberUpdate,
    GuildMembersChunk,
    GuildRoleCreate,
    GuildRoleUpdate,
    GuildRoleDelete,
    GuildScheduledEventCreate,
    GuildScheduledEventUpdate,
    GuildScheduledEventDelete,
    GuildScheduledEventUserAdd,
    GuildScheduledEventUserRemove,
    GuildSoundboardSoundCreate,
    GuildSoundboardSoundUpdate,
    GuildSoundboardSoundDelete,
    GuildSoundboardSoundsUpdate,
    SoundboardSounds,
    IntegrationCreate,
    IntegrationUpdate,
    IntegrationDelete,
    InviteCreate,
    InviteDelete,
    PresenceUpdate,
    StageInstanceCreate,
    StageInstanceUpdate,
    StageInstanceDelete,
    SubscriptionCreate,
    SubscriptionUpdate,
    SubscriptionDelete,
    UserUpdate,
    VoiceChannelStartTimeUpdate,
    VoiceChannelStatusUpdate,
    WebhooksUpdate,

    ReactionAdd,
    ReactionRemove,
    ReactionRemoveAll,
    ReactionRemoveEmoji,
    VoiceStateUpdate,
    VoiceServerUpdate,
    VoiceChannelEffect,
    TypingStart,
    MessageDeleteBulk,
    MessagePatch,
    PollVoteAdd,
    PollVoteRemove,
    Ready,
    MessageCreate,
    MessageUpdate,
    MessageDelete,
    GuildCreate,
    InteractionCreate,
    /// Any dispatch the SDK has no typed model for (or that failed to parse
    /// into its typed model). The raw payload is preserved.
    Unknown,
}

/// A parsed gateway dispatch event.
///
/// Typed variants expose parsed models; anything else is carried as
/// [`Event::Unknown`] with the raw JSON payload (typed events first, raw
/// payload second — see UNITED.md §7).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Event {
    Resumed(Box<dispatch::ResumedDispatch>),
    RateLimited(Box<dispatch::RateLimitedDispatch>),
    ApplicationCommandPermissionsUpdate(Box<dispatch::ApplicationCommandPermissionsUpdateDispatch>),
    AutoModerationRuleCreate(Box<dispatch::AutoModerationRuleCreateDispatch>),
    AutoModerationRuleUpdate(Box<dispatch::AutoModerationRuleUpdateDispatch>),
    AutoModerationRuleDelete(Box<dispatch::AutoModerationRuleDeleteDispatch>),
    AutoModerationActionExecution(Box<dispatch::AutoModerationActionExecutionDispatch>),
    ChannelCreate(Box<dispatch::ChannelCreateDispatch>),
    ChannelUpdate(Box<dispatch::ChannelUpdateDispatch>),
    ChannelDelete(Box<dispatch::ChannelDeleteDispatch>),
    ChannelInfo(Box<dispatch::ChannelInfoDispatch>),
    ChannelPinsUpdate(Box<dispatch::ChannelPinsUpdateDispatch>),
    ThreadCreate(Box<dispatch::ThreadCreateDispatch>),
    ThreadUpdate(Box<dispatch::ThreadUpdateDispatch>),
    ThreadDelete(Box<dispatch::ThreadDeleteDispatch>),
    ThreadListSync(Box<dispatch::ThreadListSyncDispatch>),
    ThreadMemberUpdate(Box<dispatch::ThreadMemberUpdateDispatch>),
    ThreadMembersUpdate(Box<dispatch::ThreadMembersUpdateDispatch>),
    EntitlementCreate(Box<dispatch::EntitlementCreateDispatch>),
    EntitlementUpdate(Box<dispatch::EntitlementUpdateDispatch>),
    EntitlementDelete(Box<dispatch::EntitlementDeleteDispatch>),
    GuildUpdate(Box<dispatch::GuildUpdateDispatch>),
    GuildDelete(Box<dispatch::GuildDeleteDispatch>),
    GuildAuditLogEntryCreate(Box<dispatch::GuildAuditLogEntryCreateDispatch>),
    GuildBanAdd(Box<dispatch::GuildBanAddDispatch>),
    GuildBanRemove(Box<dispatch::GuildBanRemoveDispatch>),
    GuildEmojisUpdate(Box<dispatch::GuildEmojisUpdateDispatch>),
    GuildStickersUpdate(Box<dispatch::GuildStickersUpdateDispatch>),
    GuildIntegrationsUpdate(Box<dispatch::GuildIntegrationsUpdateDispatch>),
    GuildMemberAdd(Box<dispatch::GuildMemberAddDispatch>),
    GuildMemberRemove(Box<dispatch::GuildMemberRemoveDispatch>),
    GuildMemberUpdate(Box<dispatch::GuildMemberUpdateDispatch>),
    GuildMembersChunk(Box<dispatch::GuildMembersChunkDispatch>),
    GuildRoleCreate(Box<dispatch::GuildRoleCreateDispatch>),
    GuildRoleUpdate(Box<dispatch::GuildRoleUpdateDispatch>),
    GuildRoleDelete(Box<dispatch::GuildRoleDeleteDispatch>),
    GuildScheduledEventCreate(Box<dispatch::GuildScheduledEventCreateDispatch>),
    GuildScheduledEventUpdate(Box<dispatch::GuildScheduledEventUpdateDispatch>),
    GuildScheduledEventDelete(Box<dispatch::GuildScheduledEventDeleteDispatch>),
    GuildScheduledEventUserAdd(Box<dispatch::GuildScheduledEventUserAddDispatch>),
    GuildScheduledEventUserRemove(Box<dispatch::GuildScheduledEventUserRemoveDispatch>),
    GuildSoundboardSoundCreate(Box<dispatch::GuildSoundboardSoundCreateDispatch>),
    GuildSoundboardSoundUpdate(Box<dispatch::GuildSoundboardSoundUpdateDispatch>),
    GuildSoundboardSoundDelete(Box<dispatch::GuildSoundboardSoundDeleteDispatch>),
    GuildSoundboardSoundsUpdate(Box<dispatch::GuildSoundboardSoundsUpdateDispatch>),
    SoundboardSounds(Box<dispatch::SoundboardSoundsDispatch>),
    IntegrationCreate(Box<dispatch::IntegrationCreateDispatch>),
    IntegrationUpdate(Box<dispatch::IntegrationUpdateDispatch>),
    IntegrationDelete(Box<dispatch::IntegrationDeleteDispatch>),
    InviteCreate(Box<dispatch::InviteCreateDispatch>),
    InviteDelete(Box<dispatch::InviteDeleteDispatch>),
    PresenceUpdate(Box<dispatch::PresenceUpdateDispatch>),
    StageInstanceCreate(Box<dispatch::StageInstanceCreateDispatch>),
    StageInstanceUpdate(Box<dispatch::StageInstanceUpdateDispatch>),
    StageInstanceDelete(Box<dispatch::StageInstanceDeleteDispatch>),
    SubscriptionCreate(Box<dispatch::SubscriptionCreateDispatch>),
    SubscriptionUpdate(Box<dispatch::SubscriptionUpdateDispatch>),
    SubscriptionDelete(Box<dispatch::SubscriptionDeleteDispatch>),
    UserUpdate(Box<dispatch::UserUpdateDispatch>),
    VoiceChannelStartTimeUpdate(Box<dispatch::VoiceChannelStartTimeUpdateDispatch>),
    VoiceChannelStatusUpdate(Box<dispatch::VoiceChannelStatusUpdateDispatch>),
    WebhooksUpdate(Box<dispatch::WebhooksUpdateDispatch>),

    ReactionAdd(crate::Reaction),
    ReactionRemove(crate::Reaction),
    ReactionRemoveAll(crate::ReactionClear),
    ReactionRemoveEmoji(crate::ReactionClear),
    VoiceStateUpdate(crate::VoiceStateUpdate),
    VoiceServerUpdate(crate::VoiceServerUpdate),
    VoiceChannelEffect(crate::VoiceChannelEffect),
    TypingStart(crate::TypingStart),
    MessageDeleteBulk(crate::BulkDeletedMessages),
    MessagePatch(crate::MessagePatch),
    PollVoteAdd(crate::PollVote),
    PollVoteRemove(crate::PollVote),
    Ready(Ready),
    MessageCreate(Message),
    MessageUpdate(Message),
    MessageDelete(DeletedMessage),
    GuildCreate(Box<Guild>),
    InteractionCreate(Box<Interaction>),
    Unknown { name: String, data: Value },
}

impl Event {
    pub fn reaction(&self) -> Option<&crate::Reaction> {
        match self {
            Self::ReactionAdd(r) | Self::ReactionRemove(r) => Some(r),
            _ => None,
        }
    }

    /// Parse a gateway dispatch (`t` + `d`) into a typed event.
    ///
    /// Unknown event names — or known names whose payloads fail to decode —
    /// fall back to [`Event::Unknown`] so no dispatch is ever lost.
    pub fn parse(name: &str, data: Value) -> Event {
        macro_rules! parse_or_raw {
            ($variant:ident) => {
                parse_or_raw!($variant, |parsed| parsed)
            };
            ($variant:ident, $wrap:expr) => {
                match serde::Deserialize::deserialize(&data) {
                    Ok(parsed) => Event::$variant(($wrap)(parsed)),
                    Err(_) => Event::Unknown {
                        name: name.to_string(),
                        data,
                    },
                }
            };
        }
        match name {
            "RESUMED" => parse_or_raw!(Resumed, Box::new),
            "RATE_LIMITED" => parse_or_raw!(RateLimited, Box::new),
            "APPLICATION_COMMAND_PERMISSIONS_UPDATE" => {
                parse_or_raw!(ApplicationCommandPermissionsUpdate, Box::new)
            }
            "AUTO_MODERATION_RULE_CREATE" => parse_or_raw!(AutoModerationRuleCreate, Box::new),
            "AUTO_MODERATION_RULE_UPDATE" => parse_or_raw!(AutoModerationRuleUpdate, Box::new),
            "AUTO_MODERATION_RULE_DELETE" => parse_or_raw!(AutoModerationRuleDelete, Box::new),
            "AUTO_MODERATION_ACTION_EXECUTION" => {
                parse_or_raw!(AutoModerationActionExecution, Box::new)
            }
            "CHANNEL_CREATE" => parse_or_raw!(ChannelCreate, Box::new),
            "CHANNEL_UPDATE" => parse_or_raw!(ChannelUpdate, Box::new),
            "CHANNEL_DELETE" => parse_or_raw!(ChannelDelete, Box::new),
            "CHANNEL_INFO" => parse_or_raw!(ChannelInfo, Box::new),
            "CHANNEL_PINS_UPDATE" => parse_or_raw!(ChannelPinsUpdate, Box::new),
            "THREAD_CREATE" => parse_or_raw!(ThreadCreate, Box::new),
            "THREAD_UPDATE" => parse_or_raw!(ThreadUpdate, Box::new),
            "THREAD_DELETE" => parse_or_raw!(ThreadDelete, Box::new),
            "THREAD_LIST_SYNC" => parse_or_raw!(ThreadListSync, Box::new),
            "THREAD_MEMBER_UPDATE" => parse_or_raw!(ThreadMemberUpdate, Box::new),
            "THREAD_MEMBERS_UPDATE" => parse_or_raw!(ThreadMembersUpdate, Box::new),
            "ENTITLEMENT_CREATE" => parse_or_raw!(EntitlementCreate, Box::new),
            "ENTITLEMENT_UPDATE" => parse_or_raw!(EntitlementUpdate, Box::new),
            "ENTITLEMENT_DELETE" => parse_or_raw!(EntitlementDelete, Box::new),
            "GUILD_UPDATE" => parse_or_raw!(GuildUpdate, Box::new),
            "GUILD_DELETE" => parse_or_raw!(GuildDelete, Box::new),
            "GUILD_AUDIT_LOG_ENTRY_CREATE" => parse_or_raw!(GuildAuditLogEntryCreate, Box::new),
            "GUILD_BAN_ADD" => parse_or_raw!(GuildBanAdd, Box::new),
            "GUILD_BAN_REMOVE" => parse_or_raw!(GuildBanRemove, Box::new),
            "GUILD_EMOJIS_UPDATE" => parse_or_raw!(GuildEmojisUpdate, Box::new),
            "GUILD_STICKERS_UPDATE" => parse_or_raw!(GuildStickersUpdate, Box::new),
            "GUILD_INTEGRATIONS_UPDATE" => parse_or_raw!(GuildIntegrationsUpdate, Box::new),
            "GUILD_MEMBER_ADD" => parse_or_raw!(GuildMemberAdd, Box::new),
            "GUILD_MEMBER_REMOVE" => parse_or_raw!(GuildMemberRemove, Box::new),
            "GUILD_MEMBER_UPDATE" => parse_or_raw!(GuildMemberUpdate, Box::new),
            "GUILD_MEMBERS_CHUNK" => parse_or_raw!(GuildMembersChunk, Box::new),
            "GUILD_ROLE_CREATE" => parse_or_raw!(GuildRoleCreate, Box::new),
            "GUILD_ROLE_UPDATE" => parse_or_raw!(GuildRoleUpdate, Box::new),
            "GUILD_ROLE_DELETE" => parse_or_raw!(GuildRoleDelete, Box::new),
            "GUILD_SCHEDULED_EVENT_CREATE" => parse_or_raw!(GuildScheduledEventCreate, Box::new),
            "GUILD_SCHEDULED_EVENT_UPDATE" => parse_or_raw!(GuildScheduledEventUpdate, Box::new),
            "GUILD_SCHEDULED_EVENT_DELETE" => parse_or_raw!(GuildScheduledEventDelete, Box::new),
            "GUILD_SCHEDULED_EVENT_USER_ADD" => parse_or_raw!(GuildScheduledEventUserAdd, Box::new),
            "GUILD_SCHEDULED_EVENT_USER_REMOVE" => {
                parse_or_raw!(GuildScheduledEventUserRemove, Box::new)
            }
            "GUILD_SOUNDBOARD_SOUND_CREATE" => parse_or_raw!(GuildSoundboardSoundCreate, Box::new),
            "GUILD_SOUNDBOARD_SOUND_UPDATE" => parse_or_raw!(GuildSoundboardSoundUpdate, Box::new),
            "GUILD_SOUNDBOARD_SOUND_DELETE" => parse_or_raw!(GuildSoundboardSoundDelete, Box::new),
            "GUILD_SOUNDBOARD_SOUNDS_UPDATE" => {
                parse_or_raw!(GuildSoundboardSoundsUpdate, Box::new)
            }
            "SOUNDBOARD_SOUNDS" => parse_or_raw!(SoundboardSounds, Box::new),
            "INTEGRATION_CREATE" => parse_or_raw!(IntegrationCreate, Box::new),
            "INTEGRATION_UPDATE" => parse_or_raw!(IntegrationUpdate, Box::new),
            "INTEGRATION_DELETE" => parse_or_raw!(IntegrationDelete, Box::new),
            "INVITE_CREATE" => parse_or_raw!(InviteCreate, Box::new),
            "INVITE_DELETE" => parse_or_raw!(InviteDelete, Box::new),
            "PRESENCE_UPDATE" => parse_or_raw!(PresenceUpdate, Box::new),
            "STAGE_INSTANCE_CREATE" => parse_or_raw!(StageInstanceCreate, Box::new),
            "STAGE_INSTANCE_UPDATE" => parse_or_raw!(StageInstanceUpdate, Box::new),
            "STAGE_INSTANCE_DELETE" => parse_or_raw!(StageInstanceDelete, Box::new),
            "SUBSCRIPTION_CREATE" => parse_or_raw!(SubscriptionCreate, Box::new),
            "SUBSCRIPTION_UPDATE" => parse_or_raw!(SubscriptionUpdate, Box::new),
            "SUBSCRIPTION_DELETE" => parse_or_raw!(SubscriptionDelete, Box::new),
            "USER_UPDATE" => parse_or_raw!(UserUpdate, Box::new),
            "VOICE_CHANNEL_START_TIME_UPDATE" => {
                parse_or_raw!(VoiceChannelStartTimeUpdate, Box::new)
            }
            "VOICE_CHANNEL_STATUS_UPDATE" => parse_or_raw!(VoiceChannelStatusUpdate, Box::new),
            "WEBHOOKS_UPDATE" => parse_or_raw!(WebhooksUpdate, Box::new),

            "MESSAGE_REACTION_ADD" => parse_or_raw!(ReactionAdd),
            "MESSAGE_REACTION_REMOVE" => parse_or_raw!(ReactionRemove),
            "MESSAGE_REACTION_REMOVE_ALL" => parse_or_raw!(ReactionRemoveAll),
            "MESSAGE_REACTION_REMOVE_EMOJI" => parse_or_raw!(ReactionRemoveEmoji),
            "VOICE_STATE_UPDATE" => parse_or_raw!(VoiceStateUpdate),
            "VOICE_SERVER_UPDATE" => parse_or_raw!(VoiceServerUpdate),
            "VOICE_CHANNEL_EFFECT_SEND" => parse_or_raw!(VoiceChannelEffect),
            "TYPING_START" => parse_or_raw!(TypingStart),
            "MESSAGE_DELETE_BULK" => parse_or_raw!(MessageDeleteBulk),
            "MESSAGE_POLL_VOTE_ADD" => parse_or_raw!(PollVoteAdd),
            "MESSAGE_POLL_VOTE_REMOVE" => parse_or_raw!(PollVoteRemove),
            "READY" => parse_or_raw!(Ready),
            "MESSAGE_CREATE" => parse_or_raw!(MessageCreate),
            "MESSAGE_UPDATE" => match serde::Deserialize::deserialize(&data) {
                Ok(message) => Event::MessageUpdate(message),
                Err(_) => parse_or_raw!(MessagePatch),
            },
            "MESSAGE_DELETE" => parse_or_raw!(MessageDelete),
            "GUILD_CREATE" => parse_or_raw!(GuildCreate, Box::new),
            "INTERACTION_CREATE" => parse_or_raw!(InteractionCreate, Box::new),
            _ => Event::Unknown {
                name: name.to_string(),
                data,
            },
        }
    }

    /// The event's route-matching kind.
    pub fn kind(&self) -> EventKind {
        match self {
            Event::ReactionAdd(_) => EventKind::ReactionAdd,
            Event::ReactionRemove(_) => EventKind::ReactionRemove,
            Event::ReactionRemoveAll(_) => EventKind::ReactionRemoveAll,
            Event::ReactionRemoveEmoji(_) => EventKind::ReactionRemoveEmoji,
            Event::VoiceStateUpdate(_) => EventKind::VoiceStateUpdate,
            Event::VoiceServerUpdate(_) => EventKind::VoiceServerUpdate,
            Event::VoiceChannelEffect(_) => EventKind::VoiceChannelEffect,
            Event::TypingStart(_) => EventKind::TypingStart,
            Event::MessageDeleteBulk(_) => EventKind::MessageDeleteBulk,
            Event::MessagePatch(_) => EventKind::MessagePatch,
            Event::PollVoteAdd(_) => EventKind::PollVoteAdd,
            Event::PollVoteRemove(_) => EventKind::PollVoteRemove,
            Event::Resumed(_) => EventKind::Resumed,
            Event::RateLimited(_) => EventKind::RateLimited,
            Event::ApplicationCommandPermissionsUpdate(_) => {
                EventKind::ApplicationCommandPermissionsUpdate
            }
            Event::AutoModerationRuleCreate(_) => EventKind::AutoModerationRuleCreate,
            Event::AutoModerationRuleUpdate(_) => EventKind::AutoModerationRuleUpdate,
            Event::AutoModerationRuleDelete(_) => EventKind::AutoModerationRuleDelete,
            Event::AutoModerationActionExecution(_) => EventKind::AutoModerationActionExecution,
            Event::ChannelCreate(_) => EventKind::ChannelCreate,
            Event::ChannelUpdate(_) => EventKind::ChannelUpdate,
            Event::ChannelDelete(_) => EventKind::ChannelDelete,
            Event::ChannelInfo(_) => EventKind::ChannelInfo,
            Event::ChannelPinsUpdate(_) => EventKind::ChannelPinsUpdate,
            Event::ThreadCreate(_) => EventKind::ThreadCreate,
            Event::ThreadUpdate(_) => EventKind::ThreadUpdate,
            Event::ThreadDelete(_) => EventKind::ThreadDelete,
            Event::ThreadListSync(_) => EventKind::ThreadListSync,
            Event::ThreadMemberUpdate(_) => EventKind::ThreadMemberUpdate,
            Event::ThreadMembersUpdate(_) => EventKind::ThreadMembersUpdate,
            Event::EntitlementCreate(_) => EventKind::EntitlementCreate,
            Event::EntitlementUpdate(_) => EventKind::EntitlementUpdate,
            Event::EntitlementDelete(_) => EventKind::EntitlementDelete,
            Event::GuildUpdate(_) => EventKind::GuildUpdate,
            Event::GuildDelete(_) => EventKind::GuildDelete,
            Event::GuildAuditLogEntryCreate(_) => EventKind::GuildAuditLogEntryCreate,
            Event::GuildBanAdd(_) => EventKind::GuildBanAdd,
            Event::GuildBanRemove(_) => EventKind::GuildBanRemove,
            Event::GuildEmojisUpdate(_) => EventKind::GuildEmojisUpdate,
            Event::GuildStickersUpdate(_) => EventKind::GuildStickersUpdate,
            Event::GuildIntegrationsUpdate(_) => EventKind::GuildIntegrationsUpdate,
            Event::GuildMemberAdd(_) => EventKind::GuildMemberAdd,
            Event::GuildMemberRemove(_) => EventKind::GuildMemberRemove,
            Event::GuildMemberUpdate(_) => EventKind::GuildMemberUpdate,
            Event::GuildMembersChunk(_) => EventKind::GuildMembersChunk,
            Event::GuildRoleCreate(_) => EventKind::GuildRoleCreate,
            Event::GuildRoleUpdate(_) => EventKind::GuildRoleUpdate,
            Event::GuildRoleDelete(_) => EventKind::GuildRoleDelete,
            Event::GuildScheduledEventCreate(_) => EventKind::GuildScheduledEventCreate,
            Event::GuildScheduledEventUpdate(_) => EventKind::GuildScheduledEventUpdate,
            Event::GuildScheduledEventDelete(_) => EventKind::GuildScheduledEventDelete,
            Event::GuildScheduledEventUserAdd(_) => EventKind::GuildScheduledEventUserAdd,
            Event::GuildScheduledEventUserRemove(_) => EventKind::GuildScheduledEventUserRemove,
            Event::GuildSoundboardSoundCreate(_) => EventKind::GuildSoundboardSoundCreate,
            Event::GuildSoundboardSoundUpdate(_) => EventKind::GuildSoundboardSoundUpdate,
            Event::GuildSoundboardSoundDelete(_) => EventKind::GuildSoundboardSoundDelete,
            Event::GuildSoundboardSoundsUpdate(_) => EventKind::GuildSoundboardSoundsUpdate,
            Event::SoundboardSounds(_) => EventKind::SoundboardSounds,
            Event::IntegrationCreate(_) => EventKind::IntegrationCreate,
            Event::IntegrationUpdate(_) => EventKind::IntegrationUpdate,
            Event::IntegrationDelete(_) => EventKind::IntegrationDelete,
            Event::InviteCreate(_) => EventKind::InviteCreate,
            Event::InviteDelete(_) => EventKind::InviteDelete,
            Event::PresenceUpdate(_) => EventKind::PresenceUpdate,
            Event::StageInstanceCreate(_) => EventKind::StageInstanceCreate,
            Event::StageInstanceUpdate(_) => EventKind::StageInstanceUpdate,
            Event::StageInstanceDelete(_) => EventKind::StageInstanceDelete,
            Event::SubscriptionCreate(_) => EventKind::SubscriptionCreate,
            Event::SubscriptionUpdate(_) => EventKind::SubscriptionUpdate,
            Event::SubscriptionDelete(_) => EventKind::SubscriptionDelete,
            Event::UserUpdate(_) => EventKind::UserUpdate,
            Event::VoiceChannelStartTimeUpdate(_) => EventKind::VoiceChannelStartTimeUpdate,
            Event::VoiceChannelStatusUpdate(_) => EventKind::VoiceChannelStatusUpdate,
            Event::WebhooksUpdate(_) => EventKind::WebhooksUpdate,
            Event::Ready(_) => EventKind::Ready,
            Event::MessageCreate(_) => EventKind::MessageCreate,
            Event::MessageUpdate(_) => EventKind::MessageUpdate,
            Event::MessageDelete(_) => EventKind::MessageDelete,
            Event::GuildCreate(_) => EventKind::GuildCreate,
            Event::InteractionCreate(_) => EventKind::InteractionCreate,
            Event::Unknown { .. } => EventKind::Unknown,
        }
    }

    /// The contained message for message-shaped events.
    pub fn message(&self) -> Option<&Message> {
        match self {
            Event::MessageCreate(message) | Event::MessageUpdate(message) => Some(message),
            _ => None,
        }
    }

    /// The contained interaction, if any.
    pub fn interaction(&self) -> Option<&Interaction> {
        match self {
            Event::InteractionCreate(interaction) => Some(interaction),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_message_create() {
        let event = Event::parse(
            "MESSAGE_CREATE",
            json!({"id":"1","channel_id":"2","author":{"id":"3","username":"u"},"content":"hi"}),
        );
        assert_eq!(event.kind(), EventKind::MessageCreate);
        assert_eq!(event.message().unwrap().content, "hi");
    }

    #[test]
    fn unknown_event_keeps_raw_payload() {
        let event = Event::parse("TYPING_START", json!({"channel_id": "1"}));
        assert_eq!(event.kind(), EventKind::Unknown);
        match event {
            Event::Unknown { name, data } => {
                assert_eq!(name, "TYPING_START");
                assert_eq!(data["channel_id"], "1");
            }
            _ => panic!("expected raw event"),
        }
    }

    #[test]
    fn undecodable_known_event_falls_back_to_unknown() {
        // Even a partial update needs both identifiers.
        let event = Event::parse("MESSAGE_UPDATE", json!({"id": "1"}));
        assert_eq!(event.kind(), EventKind::Unknown);
    }
}

#[test]
fn extended_dispatches() {
    assert_eq!(
        Event::parse("RESUMED", serde_json::json!({"session_id":"42"})).kind(),
        EventKind::Resumed
    );
    assert_eq!(
        Event::parse(
            "RATE_LIMITED",
            serde_json::json!({"opcode":8,"retry_after":1.25,"meta":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::RateLimited
    );
    assert_eq!(
        Event::parse(
            "APPLICATION_COMMAND_PERMISSIONS_UPDATE",
            serde_json::json!({"id":"42","application_id":"42","guild_id":"42","permissions":[]})
        )
        .kind(),
        EventKind::ApplicationCommandPermissionsUpdate
    );
    assert_eq!(Event::parse("AUTO_MODERATION_RULE_CREATE",serde_json::json!({"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]})).kind(),EventKind::AutoModerationRuleCreate);
    assert_eq!(Event::parse("AUTO_MODERATION_RULE_UPDATE",serde_json::json!({"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]})).kind(),EventKind::AutoModerationRuleUpdate);
    assert_eq!(Event::parse("AUTO_MODERATION_RULE_DELETE",serde_json::json!({"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]})).kind(),EventKind::AutoModerationRuleDelete);
    assert_eq!(Event::parse("AUTO_MODERATION_ACTION_EXECUTION",serde_json::json!({"guild_id":"42","action":{"guild_id":"42"},"rule_id":"42","user_id":"42","channel_id":"42","message_id":"42","content":"42"})).kind(),EventKind::AutoModerationActionExecution);
    assert_eq!(Event::parse("CHANNEL_CREATE",serde_json::json!({"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8})).kind(),EventKind::ChannelCreate);
    assert_eq!(Event::parse("CHANNEL_UPDATE",serde_json::json!({"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8})).kind(),EventKind::ChannelUpdate);
    assert_eq!(Event::parse("CHANNEL_DELETE",serde_json::json!({"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8})).kind(),EventKind::ChannelDelete);
    assert_eq!(
        Event::parse(
            "CHANNEL_INFO",
            serde_json::json!({"guild_id":"42","channels":[]})
        )
        .kind(),
        EventKind::ChannelInfo
    );
    assert_eq!(
        Event::parse(
            "CHANNEL_PINS_UPDATE",
            serde_json::json!({"guild_id":"42","channel_id":"42","last_pin_timestamp":"42"})
        )
        .kind(),
        EventKind::ChannelPinsUpdate
    );
    assert_eq!(Event::parse("THREAD_CREATE",serde_json::json!({"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}})).kind(),EventKind::ThreadCreate);
    assert_eq!(Event::parse("THREAD_UPDATE",serde_json::json!({"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}})).kind(),EventKind::ThreadUpdate);
    assert_eq!(Event::parse("THREAD_DELETE",serde_json::json!({"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}})).kind(),EventKind::ThreadDelete);
    assert_eq!(
        Event::parse(
            "THREAD_LIST_SYNC",
            serde_json::json!({"guild_id":"42","channel_ids":["42"],"threads":[],"members":[]})
        )
        .kind(),
        EventKind::ThreadListSync
    );
    assert_eq!(Event::parse("THREAD_MEMBER_UPDATE",serde_json::json!({"id":"42","guild_id":"42","user_id":"42","join_timestamp":"42","flags":8})).kind(),EventKind::ThreadMemberUpdate);
    assert_eq!(Event::parse("THREAD_MEMBERS_UPDATE",serde_json::json!({"id":"42","guild_id":"42","member_count":8,"added_members":[],"removed_member_ids":["42"]})).kind(),EventKind::ThreadMembersUpdate);
    assert_eq!(Event::parse("ENTITLEMENT_CREATE",serde_json::json!({"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true})).kind(),EventKind::EntitlementCreate);
    assert_eq!(Event::parse("ENTITLEMENT_UPDATE",serde_json::json!({"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true})).kind(),EventKind::EntitlementUpdate);
    assert_eq!(Event::parse("ENTITLEMENT_DELETE",serde_json::json!({"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true})).kind(),EventKind::EntitlementDelete);
    assert_eq!(Event::parse("GUILD_UPDATE",serde_json::json!({"id":"42","name":"42","owner_id":"42","icon":"42","roles":[],"channels":[]})).kind(),EventKind::GuildUpdate);
    assert_eq!(
        Event::parse(
            "GUILD_DELETE",
            serde_json::json!({"id":"42","unavailable":true})
        )
        .kind(),
        EventKind::GuildDelete
    );
    assert_eq!(Event::parse("GUILD_AUDIT_LOG_ENTRY_CREATE",serde_json::json!({"guild_id":"42","id":"42","action_type":8,"user_id":"42","target_id":"42","reason":"42"})).kind(),EventKind::GuildAuditLogEntryCreate);
    assert_eq!(
        Event::parse(
            "GUILD_BAN_ADD",
            serde_json::json!({"guild_id":"42","user":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::GuildBanAdd
    );
    assert_eq!(
        Event::parse(
            "GUILD_BAN_REMOVE",
            serde_json::json!({"guild_id":"42","user":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::GuildBanRemove
    );
    assert_eq!(
        Event::parse(
            "GUILD_EMOJIS_UPDATE",
            serde_json::json!({"guild_id":"42","emojis":[]})
        )
        .kind(),
        EventKind::GuildEmojisUpdate
    );
    assert_eq!(
        Event::parse(
            "GUILD_STICKERS_UPDATE",
            serde_json::json!({"guild_id":"42","stickers":[]})
        )
        .kind(),
        EventKind::GuildStickersUpdate
    );
    assert_eq!(
        Event::parse(
            "GUILD_INTEGRATIONS_UPDATE",
            serde_json::json!({"guild_id":"42"})
        )
        .kind(),
        EventKind::GuildIntegrationsUpdate
    );
    assert_eq!(Event::parse("GUILD_MEMBER_ADD",serde_json::json!({"guild_id":"42","user":{"guild_id":"42"},"nick":"42","roles":["42"],"joined_at":"42","pending":true})).kind(),EventKind::GuildMemberAdd);
    assert_eq!(
        Event::parse(
            "GUILD_MEMBER_REMOVE",
            serde_json::json!({"guild_id":"42","user":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::GuildMemberRemove
    );
    assert_eq!(Event::parse("GUILD_MEMBER_UPDATE",serde_json::json!({"guild_id":"42","user":{"guild_id":"42"},"nick":"42","roles":["42"],"joined_at":"42","pending":true})).kind(),EventKind::GuildMemberUpdate);
    assert_eq!(Event::parse("GUILD_MEMBERS_CHUNK",serde_json::json!({"guild_id":"42","members":[],"chunk_index":8,"chunk_count":8,"nonce":"42","not_found":["42"],"presences":[]})).kind(),EventKind::GuildMembersChunk);
    assert_eq!(
        Event::parse(
            "GUILD_ROLE_CREATE",
            serde_json::json!({"guild_id":"42","role":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::GuildRoleCreate
    );
    assert_eq!(
        Event::parse(
            "GUILD_ROLE_UPDATE",
            serde_json::json!({"guild_id":"42","role":{"guild_id":"42"}})
        )
        .kind(),
        EventKind::GuildRoleUpdate
    );
    assert_eq!(
        Event::parse(
            "GUILD_ROLE_DELETE",
            serde_json::json!({"guild_id":"42","role_id":"42"})
        )
        .kind(),
        EventKind::GuildRoleDelete
    );
    assert_eq!(Event::parse("GUILD_SCHEDULED_EVENT_CREATE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"})).kind(),EventKind::GuildScheduledEventCreate);
    assert_eq!(Event::parse("GUILD_SCHEDULED_EVENT_UPDATE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"})).kind(),EventKind::GuildScheduledEventUpdate);
    assert_eq!(Event::parse("GUILD_SCHEDULED_EVENT_DELETE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"})).kind(),EventKind::GuildScheduledEventDelete);
    assert_eq!(
        Event::parse(
            "GUILD_SCHEDULED_EVENT_USER_ADD",
            serde_json::json!({"guild_scheduled_event_id":"42","guild_id":"42","user_id":"42"})
        )
        .kind(),
        EventKind::GuildScheduledEventUserAdd
    );
    assert_eq!(
        Event::parse(
            "GUILD_SCHEDULED_EVENT_USER_REMOVE",
            serde_json::json!({"guild_scheduled_event_id":"42","guild_id":"42","user_id":"42"})
        )
        .kind(),
        EventKind::GuildScheduledEventUserRemove
    );
    assert_eq!(Event::parse("GUILD_SOUNDBOARD_SOUND_CREATE",serde_json::json!({"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"})).kind(),EventKind::GuildSoundboardSoundCreate);
    assert_eq!(Event::parse("GUILD_SOUNDBOARD_SOUND_UPDATE",serde_json::json!({"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"})).kind(),EventKind::GuildSoundboardSoundUpdate);
    assert_eq!(Event::parse("GUILD_SOUNDBOARD_SOUND_DELETE",serde_json::json!({"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"})).kind(),EventKind::GuildSoundboardSoundDelete);
    assert_eq!(
        Event::parse(
            "GUILD_SOUNDBOARD_SOUNDS_UPDATE",
            serde_json::json!({"guild_id":"42","soundboard_sounds":[]})
        )
        .kind(),
        EventKind::GuildSoundboardSoundsUpdate
    );
    assert_eq!(
        Event::parse(
            "SOUNDBOARD_SOUNDS",
            serde_json::json!({"guild_id":"42","soundboard_sounds":[]})
        )
        .kind(),
        EventKind::SoundboardSounds
    );
    assert_eq!(Event::parse("INTEGRATION_CREATE",serde_json::json!({"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}})).kind(),EventKind::IntegrationCreate);
    assert_eq!(Event::parse("INTEGRATION_UPDATE",serde_json::json!({"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}})).kind(),EventKind::IntegrationUpdate);
    assert_eq!(Event::parse("INTEGRATION_DELETE",serde_json::json!({"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}})).kind(),EventKind::IntegrationDelete);
    assert_eq!(Event::parse("INVITE_CREATE",serde_json::json!({"guild_id":"42","channel_id":"42","code":"42","inviter":{"guild_id":"42"},"max_age":8,"max_uses":8})).kind(),EventKind::InviteCreate);
    assert_eq!(Event::parse("INVITE_DELETE",serde_json::json!({"guild_id":"42","channel_id":"42","code":"42","inviter":{"guild_id":"42"},"max_age":8,"max_uses":8})).kind(),EventKind::InviteDelete);
    assert_eq!(Event::parse("PRESENCE_UPDATE",serde_json::json!({"guild_id":"42","user":{"guild_id":"42"},"status":"42","activities":[],"client_status":{"guild_id":"42"}})).kind(),EventKind::PresenceUpdate);
    assert_eq!(Event::parse("STAGE_INSTANCE_CREATE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"})).kind(),EventKind::StageInstanceCreate);
    assert_eq!(Event::parse("STAGE_INSTANCE_UPDATE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"})).kind(),EventKind::StageInstanceUpdate);
    assert_eq!(Event::parse("STAGE_INSTANCE_DELETE",serde_json::json!({"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"})).kind(),EventKind::StageInstanceDelete);
    assert_eq!(Event::parse("SUBSCRIPTION_CREATE",serde_json::json!({"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"})).kind(),EventKind::SubscriptionCreate);
    assert_eq!(Event::parse("SUBSCRIPTION_UPDATE",serde_json::json!({"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"})).kind(),EventKind::SubscriptionUpdate);
    assert_eq!(Event::parse("SUBSCRIPTION_DELETE",serde_json::json!({"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"})).kind(),EventKind::SubscriptionDelete);
    assert_eq!(Event::parse("USER_UPDATE",serde_json::json!({"id":"42","username":"42","global_name":"42","avatar":"42","bot":true})).kind(),EventKind::UserUpdate);
    assert_eq!(
        Event::parse(
            "VOICE_CHANNEL_START_TIME_UPDATE",
            serde_json::json!({"id":"42","guild_id":"42","voice_start_time":8})
        )
        .kind(),
        EventKind::VoiceChannelStartTimeUpdate
    );
    assert_eq!(
        Event::parse(
            "VOICE_CHANNEL_STATUS_UPDATE",
            serde_json::json!({"id":"42","guild_id":"42","status":"42"})
        )
        .kind(),
        EventKind::VoiceChannelStatusUpdate
    );
    assert_eq!(
        Event::parse(
            "WEBHOOKS_UPDATE",
            serde_json::json!({"guild_id":"42","channel_id":"42"})
        )
        .kind(),
        EventKind::WebhooksUpdate
    );
}
