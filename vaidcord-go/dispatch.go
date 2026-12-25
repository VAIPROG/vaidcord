package vaidcord

import "encoding/json"

type ResumedDispatch struct {
	SessionID string `json:"session_id"`
}

const EventRateLimited EventType = "RATE_LIMITED"

type RateLimitedDispatch struct {
	Opcode     int64                      `json:"opcode"`
	RetryAfter float64                    `json:"retry_after"`
	Meta       map[string]json.RawMessage `json:"meta"`
}

const EventApplicationCommandPermissionsUpdate EventType = "APPLICATION_COMMAND_PERMISSIONS_UPDATE"

type ApplicationCommandPermissionsUpdateDispatch struct {
	ID            string            `json:"id"`
	ApplicationID string            `json:"application_id"`
	GuildID       string            `json:"guild_id"`
	Permissions   []json.RawMessage `json:"permissions"`
}

const EventAutoModerationRuleCreate EventType = "AUTO_MODERATION_RULE_CREATE"

type AutoModerationRuleCreateDispatch struct {
	ID          string            `json:"id"`
	GuildID     string            `json:"guild_id"`
	Name        string            `json:"name"`
	CreatorID   string            `json:"creator_id"`
	EventType   int64             `json:"event_type"`
	TriggerType int64             `json:"trigger_type"`
	Enabled     bool              `json:"enabled"`
	Actions     []json.RawMessage `json:"actions"`
}

const EventAutoModerationRuleUpdate EventType = "AUTO_MODERATION_RULE_UPDATE"

type AutoModerationRuleUpdateDispatch struct {
	ID          string            `json:"id"`
	GuildID     string            `json:"guild_id"`
	Name        string            `json:"name"`
	CreatorID   string            `json:"creator_id"`
	EventType   int64             `json:"event_type"`
	TriggerType int64             `json:"trigger_type"`
	Enabled     bool              `json:"enabled"`
	Actions     []json.RawMessage `json:"actions"`
}

const EventAutoModerationRuleDelete EventType = "AUTO_MODERATION_RULE_DELETE"

type AutoModerationRuleDeleteDispatch struct {
	ID          string            `json:"id"`
	GuildID     string            `json:"guild_id"`
	Name        string            `json:"name"`
	CreatorID   string            `json:"creator_id"`
	EventType   int64             `json:"event_type"`
	TriggerType int64             `json:"trigger_type"`
	Enabled     bool              `json:"enabled"`
	Actions     []json.RawMessage `json:"actions"`
}

const EventAutoModerationActionExecution EventType = "AUTO_MODERATION_ACTION_EXECUTION"

type AutoModerationActionExecutionDispatch struct {
	GuildID   string                     `json:"guild_id"`
	Action    map[string]json.RawMessage `json:"action"`
	RuleID    string                     `json:"rule_id"`
	UserID    string                     `json:"user_id"`
	ChannelID string                     `json:"channel_id"`
	MessageID string                     `json:"message_id"`
	Content   string                     `json:"content"`
}

const EventChannelCreate EventType = "CHANNEL_CREATE"

type ChannelCreateDispatch struct {
	ID       string `json:"id"`
	GuildID  string `json:"guild_id"`
	Type     int64  `json:"type"`
	Name     string `json:"name"`
	ParentID string `json:"parent_id"`
	Topic    string `json:"topic"`
	Position int64  `json:"position"`
}

const EventChannelUpdate EventType = "CHANNEL_UPDATE"

type ChannelUpdateDispatch struct {
	ID       string `json:"id"`
	GuildID  string `json:"guild_id"`
	Type     int64  `json:"type"`
	Name     string `json:"name"`
	ParentID string `json:"parent_id"`
	Topic    string `json:"topic"`
	Position int64  `json:"position"`
}

const EventChannelDelete EventType = "CHANNEL_DELETE"

type ChannelDeleteDispatch struct {
	ID       string `json:"id"`
	GuildID  string `json:"guild_id"`
	Type     int64  `json:"type"`
	Name     string `json:"name"`
	ParentID string `json:"parent_id"`
	Topic    string `json:"topic"`
	Position int64  `json:"position"`
}

const EventChannelInfo EventType = "CHANNEL_INFO"

type ChannelInfoDispatch struct {
	GuildID  string            `json:"guild_id"`
	Channels []json.RawMessage `json:"channels"`
}

const EventChannelPinsUpdate EventType = "CHANNEL_PINS_UPDATE"

type ChannelPinsUpdateDispatch struct {
	GuildID          string `json:"guild_id"`
	ChannelID        string `json:"channel_id"`
	LastPinTimestamp string `json:"last_pin_timestamp"`
}

const EventThreadCreate EventType = "THREAD_CREATE"

type ThreadCreateDispatch struct {
	ID             string                     `json:"id"`
	GuildID        string                     `json:"guild_id"`
	ParentID       string                     `json:"parent_id"`
	OwnerID        string                     `json:"owner_id"`
	Name           string                     `json:"name"`
	Type           int64                      `json:"type"`
	ThreadMetadata map[string]json.RawMessage `json:"thread_metadata"`
}

const EventThreadUpdate EventType = "THREAD_UPDATE"

type ThreadUpdateDispatch struct {
	ID             string                     `json:"id"`
	GuildID        string                     `json:"guild_id"`
	ParentID       string                     `json:"parent_id"`
	OwnerID        string                     `json:"owner_id"`
	Name           string                     `json:"name"`
	Type           int64                      `json:"type"`
	ThreadMetadata map[string]json.RawMessage `json:"thread_metadata"`
}

const EventThreadDelete EventType = "THREAD_DELETE"

type ThreadDeleteDispatch struct {
	ID             string                     `json:"id"`
	GuildID        string                     `json:"guild_id"`
	ParentID       string                     `json:"parent_id"`
	OwnerID        string                     `json:"owner_id"`
	Name           string                     `json:"name"`
	Type           int64                      `json:"type"`
	ThreadMetadata map[string]json.RawMessage `json:"thread_metadata"`
}

const EventThreadListSync EventType = "THREAD_LIST_SYNC"

type ThreadListSyncDispatch struct {
	GuildID    string            `json:"guild_id"`
	ChannelIDs []string          `json:"channel_ids"`
	Threads    []json.RawMessage `json:"threads"`
	Members    []json.RawMessage `json:"members"`
}

const EventThreadMemberUpdate EventType = "THREAD_MEMBER_UPDATE"

type ThreadMemberUpdateDispatch struct {
	ID            string `json:"id"`
	GuildID       string `json:"guild_id"`
	UserID        string `json:"user_id"`
	JoinTimestamp string `json:"join_timestamp"`
	Flags         int64  `json:"flags"`
}

const EventThreadMembersUpdate EventType = "THREAD_MEMBERS_UPDATE"

type ThreadMembersUpdateDispatch struct {
	ID               string            `json:"id"`
	GuildID          string            `json:"guild_id"`
	MemberCount      int64             `json:"member_count"`
	AddedMembers     []json.RawMessage `json:"added_members"`
	RemovedMemberIDs []string          `json:"removed_member_ids"`
}

const EventEntitlementCreate EventType = "ENTITLEMENT_CREATE"

type EntitlementCreateDispatch struct {
	ID            string `json:"id"`
	SkuID         string `json:"sku_id"`
	ApplicationID string `json:"application_id"`
	UserID        string `json:"user_id"`
	GuildID       string `json:"guild_id"`
	Type          int64  `json:"type"`
	Deleted       bool   `json:"deleted"`
	Consumed      bool   `json:"consumed"`
}

const EventEntitlementUpdate EventType = "ENTITLEMENT_UPDATE"

type EntitlementUpdateDispatch struct {
	ID            string `json:"id"`
	SkuID         string `json:"sku_id"`
	ApplicationID string `json:"application_id"`
	UserID        string `json:"user_id"`
	GuildID       string `json:"guild_id"`
	Type          int64  `json:"type"`
	Deleted       bool   `json:"deleted"`
	Consumed      bool   `json:"consumed"`
}

const EventEntitlementDelete EventType = "ENTITLEMENT_DELETE"

type EntitlementDeleteDispatch struct {
	ID            string `json:"id"`
	SkuID         string `json:"sku_id"`
	ApplicationID string `json:"application_id"`
	UserID        string `json:"user_id"`
	GuildID       string `json:"guild_id"`
	Type          int64  `json:"type"`
	Deleted       bool   `json:"deleted"`
	Consumed      bool   `json:"consumed"`
}

const EventGuildUpdate EventType = "GUILD_UPDATE"

type GuildUpdateDispatch struct {
	ID       string            `json:"id"`
	Name     string            `json:"name"`
	OwnerID  string            `json:"owner_id"`
	Icon     string            `json:"icon"`
	Roles    []json.RawMessage `json:"roles"`
	Channels []json.RawMessage `json:"channels"`
}

const EventGuildDelete EventType = "GUILD_DELETE"

type GuildDeleteDispatch struct {
	ID          string `json:"id"`
	Unavailable bool   `json:"unavailable"`
}

const EventGuildAuditLogEntryCreate EventType = "GUILD_AUDIT_LOG_ENTRY_CREATE"

type GuildAuditLogEntryCreateDispatch struct {
	GuildID    string `json:"guild_id"`
	ID         string `json:"id"`
	ActionType int64  `json:"action_type"`
	UserID     string `json:"user_id"`
	TargetID   string `json:"target_id"`
	Reason     string `json:"reason"`
}

const EventGuildBanAdd EventType = "GUILD_BAN_ADD"

type GuildBanAddDispatch struct {
	GuildID string                     `json:"guild_id"`
	User    map[string]json.RawMessage `json:"user"`
}

const EventGuildBanRemove EventType = "GUILD_BAN_REMOVE"

type GuildBanRemoveDispatch struct {
	GuildID string                     `json:"guild_id"`
	User    map[string]json.RawMessage `json:"user"`
}

const EventGuildEmojisUpdate EventType = "GUILD_EMOJIS_UPDATE"

type GuildEmojisUpdateDispatch struct {
	GuildID string            `json:"guild_id"`
	Emojis  []json.RawMessage `json:"emojis"`
}

const EventGuildStickersUpdate EventType = "GUILD_STICKERS_UPDATE"

type GuildStickersUpdateDispatch struct {
	GuildID  string            `json:"guild_id"`
	Stickers []json.RawMessage `json:"stickers"`
}

const EventGuildIntegrationsUpdate EventType = "GUILD_INTEGRATIONS_UPDATE"

type GuildIntegrationsUpdateDispatch struct {
	GuildID string `json:"guild_id"`
}

const EventGuildMemberAdd EventType = "GUILD_MEMBER_ADD"

type GuildMemberAddDispatch struct {
	GuildID  string                     `json:"guild_id"`
	User     map[string]json.RawMessage `json:"user"`
	Nick     string                     `json:"nick"`
	Roles    []string                   `json:"roles"`
	JoinedAt string                     `json:"joined_at"`
	Pending  bool                       `json:"pending"`
}

const EventGuildMemberRemove EventType = "GUILD_MEMBER_REMOVE"

type GuildMemberRemoveDispatch struct {
	GuildID string                     `json:"guild_id"`
	User    map[string]json.RawMessage `json:"user"`
}

const EventGuildMemberUpdate EventType = "GUILD_MEMBER_UPDATE"

type GuildMemberUpdateDispatch struct {
	GuildID  string                     `json:"guild_id"`
	User     map[string]json.RawMessage `json:"user"`
	Nick     string                     `json:"nick"`
	Roles    []string                   `json:"roles"`
	JoinedAt string                     `json:"joined_at"`
	Pending  bool                       `json:"pending"`
}

const EventGuildMembersChunk EventType = "GUILD_MEMBERS_CHUNK"

type GuildMembersChunkDispatch struct {
	GuildID    string            `json:"guild_id"`
	Members    []json.RawMessage `json:"members"`
	ChunkIndex int64             `json:"chunk_index"`
	ChunkCount int64             `json:"chunk_count"`
	Nonce      string            `json:"nonce"`
	NotFound   []string          `json:"not_found"`
	Presences  []json.RawMessage `json:"presences"`
}

const EventGuildRoleCreate EventType = "GUILD_ROLE_CREATE"

type GuildRoleCreateDispatch struct {
	GuildID string                     `json:"guild_id"`
	Role    map[string]json.RawMessage `json:"role"`
}

const EventGuildRoleUpdate EventType = "GUILD_ROLE_UPDATE"

type GuildRoleUpdateDispatch struct {
	GuildID string                     `json:"guild_id"`
	Role    map[string]json.RawMessage `json:"role"`
}

const EventGuildRoleDelete EventType = "GUILD_ROLE_DELETE"

type GuildRoleDeleteDispatch struct {
	GuildID string `json:"guild_id"`
	RoleID  string `json:"role_id"`
}

const EventGuildScheduledEventCreate EventType = "GUILD_SCHEDULED_EVENT_CREATE"

type GuildScheduledEventCreateDispatch struct {
	ID                 string `json:"id"`
	GuildID            string `json:"guild_id"`
	ChannelID          string `json:"channel_id"`
	Name               string `json:"name"`
	Status             int64  `json:"status"`
	ScheduledStartTime string `json:"scheduled_start_time"`
	ScheduledEndTime   string `json:"scheduled_end_time"`
}

const EventGuildScheduledEventUpdate EventType = "GUILD_SCHEDULED_EVENT_UPDATE"

type GuildScheduledEventUpdateDispatch struct {
	ID                 string `json:"id"`
	GuildID            string `json:"guild_id"`
	ChannelID          string `json:"channel_id"`
	Name               string `json:"name"`
	Status             int64  `json:"status"`
	ScheduledStartTime string `json:"scheduled_start_time"`
	ScheduledEndTime   string `json:"scheduled_end_time"`
}

const EventGuildScheduledEventDelete EventType = "GUILD_SCHEDULED_EVENT_DELETE"

type GuildScheduledEventDeleteDispatch struct {
	ID                 string `json:"id"`
	GuildID            string `json:"guild_id"`
	ChannelID          string `json:"channel_id"`
	Name               string `json:"name"`
	Status             int64  `json:"status"`
	ScheduledStartTime string `json:"scheduled_start_time"`
	ScheduledEndTime   string `json:"scheduled_end_time"`
}

const EventGuildScheduledEventUserAdd EventType = "GUILD_SCHEDULED_EVENT_USER_ADD"

type GuildScheduledEventUserAddDispatch struct {
	GuildScheduledEventID string `json:"guild_scheduled_event_id"`
	GuildID               string `json:"guild_id"`
	UserID                string `json:"user_id"`
}

const EventGuildScheduledEventUserRemove EventType = "GUILD_SCHEDULED_EVENT_USER_REMOVE"

type GuildScheduledEventUserRemoveDispatch struct {
	GuildScheduledEventID string `json:"guild_scheduled_event_id"`
	GuildID               string `json:"guild_id"`
	UserID                string `json:"user_id"`
}

const EventGuildSoundboardSoundCreate EventType = "GUILD_SOUNDBOARD_SOUND_CREATE"

type GuildSoundboardSoundCreateDispatch struct {
	GuildID   string  `json:"guild_id"`
	SoundID   string  `json:"sound_id"`
	Name      string  `json:"name"`
	Volume    float64 `json:"volume"`
	EmojiID   string  `json:"emoji_id"`
	EmojiName string  `json:"emoji_name"`
}

const EventGuildSoundboardSoundUpdate EventType = "GUILD_SOUNDBOARD_SOUND_UPDATE"

type GuildSoundboardSoundUpdateDispatch struct {
	GuildID   string  `json:"guild_id"`
	SoundID   string  `json:"sound_id"`
	Name      string  `json:"name"`
	Volume    float64 `json:"volume"`
	EmojiID   string  `json:"emoji_id"`
	EmojiName string  `json:"emoji_name"`
}

const EventGuildSoundboardSoundDelete EventType = "GUILD_SOUNDBOARD_SOUND_DELETE"

type GuildSoundboardSoundDeleteDispatch struct {
	GuildID   string  `json:"guild_id"`
	SoundID   string  `json:"sound_id"`
	Name      string  `json:"name"`
	Volume    float64 `json:"volume"`
	EmojiID   string  `json:"emoji_id"`
	EmojiName string  `json:"emoji_name"`
}

const EventGuildSoundboardSoundsUpdate EventType = "GUILD_SOUNDBOARD_SOUNDS_UPDATE"

type GuildSoundboardSoundsUpdateDispatch struct {
	GuildID          string            `json:"guild_id"`
	SoundboardSounds []json.RawMessage `json:"soundboard_sounds"`
}

const EventSoundboardSounds EventType = "SOUNDBOARD_SOUNDS"

type SoundboardSoundsDispatch struct {
	GuildID          string            `json:"guild_id"`
	SoundboardSounds []json.RawMessage `json:"soundboard_sounds"`
}

const EventIntegrationCreate EventType = "INTEGRATION_CREATE"

type IntegrationCreateDispatch struct {
	ID            string                     `json:"id"`
	GuildID       string                     `json:"guild_id"`
	ApplicationID string                     `json:"application_id"`
	Name          string                     `json:"name"`
	Type          string                     `json:"type"`
	Enabled       bool                       `json:"enabled"`
	Account       map[string]json.RawMessage `json:"account"`
}

const EventIntegrationUpdate EventType = "INTEGRATION_UPDATE"

type IntegrationUpdateDispatch struct {
	ID            string                     `json:"id"`
	GuildID       string                     `json:"guild_id"`
	ApplicationID string                     `json:"application_id"`
	Name          string                     `json:"name"`
	Type          string                     `json:"type"`
	Enabled       bool                       `json:"enabled"`
	Account       map[string]json.RawMessage `json:"account"`
}

const EventIntegrationDelete EventType = "INTEGRATION_DELETE"

type IntegrationDeleteDispatch struct {
	ID            string                     `json:"id"`
	GuildID       string                     `json:"guild_id"`
	ApplicationID string                     `json:"application_id"`
	Name          string                     `json:"name"`
	Type          string                     `json:"type"`
	Enabled       bool                       `json:"enabled"`
	Account       map[string]json.RawMessage `json:"account"`
}

const EventInviteCreate EventType = "INVITE_CREATE"

type InviteCreateDispatch struct {
	GuildID   string                     `json:"guild_id"`
	ChannelID string                     `json:"channel_id"`
	Code      string                     `json:"code"`
	Inviter   map[string]json.RawMessage `json:"inviter"`
	MaxAge    int64                      `json:"max_age"`
	MaxUses   int64                      `json:"max_uses"`
}

const EventInviteDelete EventType = "INVITE_DELETE"

type InviteDeleteDispatch struct {
	GuildID   string                     `json:"guild_id"`
	ChannelID string                     `json:"channel_id"`
	Code      string                     `json:"code"`
	Inviter   map[string]json.RawMessage `json:"inviter"`
	MaxAge    int64                      `json:"max_age"`
	MaxUses   int64                      `json:"max_uses"`
}

const EventPresenceUpdate EventType = "PRESENCE_UPDATE"

type PresenceUpdateDispatch struct {
	GuildID      string                     `json:"guild_id"`
	User         map[string]json.RawMessage `json:"user"`
	Status       string                     `json:"status"`
	Activities   []json.RawMessage          `json:"activities"`
	ClientStatus map[string]json.RawMessage `json:"client_status"`
}

const EventStageInstanceCreate EventType = "STAGE_INSTANCE_CREATE"

type StageInstanceCreateDispatch struct {
	ID                    string `json:"id"`
	GuildID               string `json:"guild_id"`
	ChannelID             string `json:"channel_id"`
	Topic                 string `json:"topic"`
	PrivacyLevel          int64  `json:"privacy_level"`
	GuildScheduledEventID string `json:"guild_scheduled_event_id"`
}

const EventStageInstanceUpdate EventType = "STAGE_INSTANCE_UPDATE"

type StageInstanceUpdateDispatch struct {
	ID                    string `json:"id"`
	GuildID               string `json:"guild_id"`
	ChannelID             string `json:"channel_id"`
	Topic                 string `json:"topic"`
	PrivacyLevel          int64  `json:"privacy_level"`
	GuildScheduledEventID string `json:"guild_scheduled_event_id"`
}

const EventStageInstanceDelete EventType = "STAGE_INSTANCE_DELETE"

type StageInstanceDeleteDispatch struct {
	ID                    string `json:"id"`
	GuildID               string `json:"guild_id"`
	ChannelID             string `json:"channel_id"`
	Topic                 string `json:"topic"`
	PrivacyLevel          int64  `json:"privacy_level"`
	GuildScheduledEventID string `json:"guild_scheduled_event_id"`
}

const EventSubscriptionCreate EventType = "SUBSCRIPTION_CREATE"

type SubscriptionCreateDispatch struct {
	ID                 string   `json:"id"`
	UserID             string   `json:"user_id"`
	SkuIDs             []string `json:"sku_ids"`
	EntitlementIDs     []string `json:"entitlement_ids"`
	Status             int64    `json:"status"`
	CurrentPeriodStart string   `json:"current_period_start"`
	CurrentPeriodEnd   string   `json:"current_period_end"`
}

const EventSubscriptionUpdate EventType = "SUBSCRIPTION_UPDATE"

type SubscriptionUpdateDispatch struct {
	ID                 string   `json:"id"`
	UserID             string   `json:"user_id"`
	SkuIDs             []string `json:"sku_ids"`
	EntitlementIDs     []string `json:"entitlement_ids"`
	Status             int64    `json:"status"`
	CurrentPeriodStart string   `json:"current_period_start"`
	CurrentPeriodEnd   string   `json:"current_period_end"`
}

const EventSubscriptionDelete EventType = "SUBSCRIPTION_DELETE"

type SubscriptionDeleteDispatch struct {
	ID                 string   `json:"id"`
	UserID             string   `json:"user_id"`
	SkuIDs             []string `json:"sku_ids"`
	EntitlementIDs     []string `json:"entitlement_ids"`
	Status             int64    `json:"status"`
	CurrentPeriodStart string   `json:"current_period_start"`
	CurrentPeriodEnd   string   `json:"current_period_end"`
}

const EventUserUpdate EventType = "USER_UPDATE"

type UserUpdateDispatch struct {
	ID         string `json:"id"`
	Username   string `json:"username"`
	GlobalName string `json:"global_name"`
	Avatar     string `json:"avatar"`
	Bot        bool   `json:"bot"`
}

const EventVoiceChannelStartTimeUpdate EventType = "VOICE_CHANNEL_START_TIME_UPDATE"

type VoiceChannelStartTimeUpdateDispatch struct {
	ID             string `json:"id"`
	GuildID        string `json:"guild_id"`
	VoiceStartTime int64  `json:"voice_start_time"`
}

const EventVoiceChannelStatusUpdate EventType = "VOICE_CHANNEL_STATUS_UPDATE"

type VoiceChannelStatusUpdateDispatch struct {
	ID      string `json:"id"`
	GuildID string `json:"guild_id"`
	Status  string `json:"status"`
}

const EventWebhooksUpdate EventType = "WEBHOOKS_UPDATE"

type WebhooksUpdateDispatch struct {
	GuildID   string `json:"guild_id"`
	ChannelID string `json:"channel_id"`
}
