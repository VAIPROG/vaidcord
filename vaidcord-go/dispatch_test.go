package vaidcord

import (
	"encoding/json"
	"testing"
)

func TestExtendedDispatch(t *testing.T) {
	if e, ok := ParseDispatch(GatewayDispatch{Type: "RESUMED", Data: json.RawMessage(`{"session_id":"42"}`)}); !ok || e.Resumed == nil {
		t.Fatal("RESUMED")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "RATE_LIMITED", Data: json.RawMessage(`{"opcode":8,"retry_after":1.25,"meta":{"guild_id":"42"}}`)}); !ok || e.RateLimited == nil {
		t.Fatal("RATE_LIMITED")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "APPLICATION_COMMAND_PERMISSIONS_UPDATE", Data: json.RawMessage(`{"id":"42","application_id":"42","guild_id":"42","permissions":[]}`)}); !ok || e.ApplicationCommandPermissionsUpdate == nil {
		t.Fatal("APPLICATION_COMMAND_PERMISSIONS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "AUTO_MODERATION_RULE_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]}`)}); !ok || e.AutoModerationRuleCreate == nil {
		t.Fatal("AUTO_MODERATION_RULE_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "AUTO_MODERATION_RULE_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]}`)}); !ok || e.AutoModerationRuleUpdate == nil {
		t.Fatal("AUTO_MODERATION_RULE_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "AUTO_MODERATION_RULE_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","name":"42","creator_id":"42","event_type":8,"trigger_type":8,"enabled":true,"actions":[]}`)}); !ok || e.AutoModerationRuleDelete == nil {
		t.Fatal("AUTO_MODERATION_RULE_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "AUTO_MODERATION_ACTION_EXECUTION", Data: json.RawMessage(`{"guild_id":"42","action":{"guild_id":"42"},"rule_id":"42","user_id":"42","channel_id":"42","message_id":"42","content":"42"}`)}); !ok || e.AutoModerationActionExecution == nil {
		t.Fatal("AUTO_MODERATION_ACTION_EXECUTION")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "CHANNEL_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8}`)}); !ok || e.ChannelCreate == nil {
		t.Fatal("CHANNEL_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "CHANNEL_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8}`)}); !ok || e.ChannelUpdate == nil {
		t.Fatal("CHANNEL_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "CHANNEL_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","type":8,"name":"42","parent_id":"42","topic":"42","position":8}`)}); !ok || e.ChannelDelete == nil {
		t.Fatal("CHANNEL_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "CHANNEL_INFO", Data: json.RawMessage(`{"guild_id":"42","channels":[]}`)}); !ok || e.ChannelInfo == nil {
		t.Fatal("CHANNEL_INFO")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "CHANNEL_PINS_UPDATE", Data: json.RawMessage(`{"guild_id":"42","channel_id":"42","last_pin_timestamp":"42"}`)}); !ok || e.ChannelPinsUpdate == nil {
		t.Fatal("CHANNEL_PINS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}}`)}); !ok || e.ThreadCreate == nil {
		t.Fatal("THREAD_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}}`)}); !ok || e.ThreadUpdate == nil {
		t.Fatal("THREAD_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","parent_id":"42","owner_id":"42","name":"42","type":8,"thread_metadata":{"guild_id":"42"}}`)}); !ok || e.ThreadDelete == nil {
		t.Fatal("THREAD_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_LIST_SYNC", Data: json.RawMessage(`{"guild_id":"42","channel_ids":["42"],"threads":[],"members":[]}`)}); !ok || e.ThreadListSync == nil {
		t.Fatal("THREAD_LIST_SYNC")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_MEMBER_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","user_id":"42","join_timestamp":"42","flags":8}`)}); !ok || e.ThreadMemberUpdate == nil {
		t.Fatal("THREAD_MEMBER_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "THREAD_MEMBERS_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","member_count":8,"added_members":[],"removed_member_ids":["42"]}`)}); !ok || e.ThreadMembersUpdate == nil {
		t.Fatal("THREAD_MEMBERS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "ENTITLEMENT_CREATE", Data: json.RawMessage(`{"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true}`)}); !ok || e.EntitlementCreate == nil {
		t.Fatal("ENTITLEMENT_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "ENTITLEMENT_UPDATE", Data: json.RawMessage(`{"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true}`)}); !ok || e.EntitlementUpdate == nil {
		t.Fatal("ENTITLEMENT_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "ENTITLEMENT_DELETE", Data: json.RawMessage(`{"id":"42","sku_id":"42","application_id":"42","user_id":"42","guild_id":"42","type":8,"deleted":true,"consumed":true}`)}); !ok || e.EntitlementDelete == nil {
		t.Fatal("ENTITLEMENT_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_UPDATE", Data: json.RawMessage(`{"id":"42","name":"42","owner_id":"42","icon":"42","roles":[],"channels":[]}`)}); !ok || e.GuildUpdate == nil {
		t.Fatal("GUILD_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_DELETE", Data: json.RawMessage(`{"id":"42","unavailable":true}`)}); !ok || e.GuildDelete == nil {
		t.Fatal("GUILD_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_AUDIT_LOG_ENTRY_CREATE", Data: json.RawMessage(`{"guild_id":"42","id":"42","action_type":8,"user_id":"42","target_id":"42","reason":"42"}`)}); !ok || e.GuildAuditLogEntryCreate == nil {
		t.Fatal("GUILD_AUDIT_LOG_ENTRY_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_BAN_ADD", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"}}`)}); !ok || e.GuildBanAdd == nil {
		t.Fatal("GUILD_BAN_ADD")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_BAN_REMOVE", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"}}`)}); !ok || e.GuildBanRemove == nil {
		t.Fatal("GUILD_BAN_REMOVE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_EMOJIS_UPDATE", Data: json.RawMessage(`{"guild_id":"42","emojis":[]}`)}); !ok || e.GuildEmojisUpdate == nil {
		t.Fatal("GUILD_EMOJIS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_STICKERS_UPDATE", Data: json.RawMessage(`{"guild_id":"42","stickers":[]}`)}); !ok || e.GuildStickersUpdate == nil {
		t.Fatal("GUILD_STICKERS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_INTEGRATIONS_UPDATE", Data: json.RawMessage(`{"guild_id":"42"}`)}); !ok || e.GuildIntegrationsUpdate == nil {
		t.Fatal("GUILD_INTEGRATIONS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_MEMBER_ADD", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"},"nick":"42","roles":["42"],"joined_at":"42","pending":true}`)}); !ok || e.GuildMemberAdd == nil {
		t.Fatal("GUILD_MEMBER_ADD")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_MEMBER_REMOVE", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"}}`)}); !ok || e.GuildMemberRemove == nil {
		t.Fatal("GUILD_MEMBER_REMOVE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_MEMBER_UPDATE", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"},"nick":"42","roles":["42"],"joined_at":"42","pending":true}`)}); !ok || e.GuildMemberUpdate == nil {
		t.Fatal("GUILD_MEMBER_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_MEMBERS_CHUNK", Data: json.RawMessage(`{"guild_id":"42","members":[],"chunk_index":8,"chunk_count":8,"nonce":"42","not_found":["42"],"presences":[]}`)}); !ok || e.GuildMembersChunk == nil {
		t.Fatal("GUILD_MEMBERS_CHUNK")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_ROLE_CREATE", Data: json.RawMessage(`{"guild_id":"42","role":{"guild_id":"42"}}`)}); !ok || e.GuildRoleCreate == nil {
		t.Fatal("GUILD_ROLE_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_ROLE_UPDATE", Data: json.RawMessage(`{"guild_id":"42","role":{"guild_id":"42"}}`)}); !ok || e.GuildRoleUpdate == nil {
		t.Fatal("GUILD_ROLE_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_ROLE_DELETE", Data: json.RawMessage(`{"guild_id":"42","role_id":"42"}`)}); !ok || e.GuildRoleDelete == nil {
		t.Fatal("GUILD_ROLE_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SCHEDULED_EVENT_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"}`)}); !ok || e.GuildScheduledEventCreate == nil {
		t.Fatal("GUILD_SCHEDULED_EVENT_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SCHEDULED_EVENT_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"}`)}); !ok || e.GuildScheduledEventUpdate == nil {
		t.Fatal("GUILD_SCHEDULED_EVENT_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SCHEDULED_EVENT_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","name":"42","status":8,"scheduled_start_time":"42","scheduled_end_time":"42"}`)}); !ok || e.GuildScheduledEventDelete == nil {
		t.Fatal("GUILD_SCHEDULED_EVENT_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SCHEDULED_EVENT_USER_ADD", Data: json.RawMessage(`{"guild_scheduled_event_id":"42","guild_id":"42","user_id":"42"}`)}); !ok || e.GuildScheduledEventUserAdd == nil {
		t.Fatal("GUILD_SCHEDULED_EVENT_USER_ADD")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SCHEDULED_EVENT_USER_REMOVE", Data: json.RawMessage(`{"guild_scheduled_event_id":"42","guild_id":"42","user_id":"42"}`)}); !ok || e.GuildScheduledEventUserRemove == nil {
		t.Fatal("GUILD_SCHEDULED_EVENT_USER_REMOVE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SOUNDBOARD_SOUND_CREATE", Data: json.RawMessage(`{"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"}`)}); !ok || e.GuildSoundboardSoundCreate == nil {
		t.Fatal("GUILD_SOUNDBOARD_SOUND_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SOUNDBOARD_SOUND_UPDATE", Data: json.RawMessage(`{"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"}`)}); !ok || e.GuildSoundboardSoundUpdate == nil {
		t.Fatal("GUILD_SOUNDBOARD_SOUND_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SOUNDBOARD_SOUND_DELETE", Data: json.RawMessage(`{"guild_id":"42","sound_id":"42","name":"42","volume":1.25,"emoji_id":"42","emoji_name":"42"}`)}); !ok || e.GuildSoundboardSoundDelete == nil {
		t.Fatal("GUILD_SOUNDBOARD_SOUND_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "GUILD_SOUNDBOARD_SOUNDS_UPDATE", Data: json.RawMessage(`{"guild_id":"42","soundboard_sounds":[]}`)}); !ok || e.GuildSoundboardSoundsUpdate == nil {
		t.Fatal("GUILD_SOUNDBOARD_SOUNDS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "SOUNDBOARD_SOUNDS", Data: json.RawMessage(`{"guild_id":"42","soundboard_sounds":[]}`)}); !ok || e.SoundboardSounds == nil {
		t.Fatal("SOUNDBOARD_SOUNDS")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "INTEGRATION_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}}`)}); !ok || e.IntegrationCreate == nil {
		t.Fatal("INTEGRATION_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "INTEGRATION_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}}`)}); !ok || e.IntegrationUpdate == nil {
		t.Fatal("INTEGRATION_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "INTEGRATION_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","application_id":"42","name":"42","type":"42","enabled":true,"account":{"guild_id":"42"}}`)}); !ok || e.IntegrationDelete == nil {
		t.Fatal("INTEGRATION_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "INVITE_CREATE", Data: json.RawMessage(`{"guild_id":"42","channel_id":"42","code":"42","inviter":{"guild_id":"42"},"max_age":8,"max_uses":8}`)}); !ok || e.InviteCreate == nil {
		t.Fatal("INVITE_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "INVITE_DELETE", Data: json.RawMessage(`{"guild_id":"42","channel_id":"42","code":"42","inviter":{"guild_id":"42"},"max_age":8,"max_uses":8}`)}); !ok || e.InviteDelete == nil {
		t.Fatal("INVITE_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "PRESENCE_UPDATE", Data: json.RawMessage(`{"guild_id":"42","user":{"guild_id":"42"},"status":"42","activities":[],"client_status":{"guild_id":"42"}}`)}); !ok || e.PresenceUpdate == nil {
		t.Fatal("PRESENCE_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "STAGE_INSTANCE_CREATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"}`)}); !ok || e.StageInstanceCreate == nil {
		t.Fatal("STAGE_INSTANCE_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "STAGE_INSTANCE_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"}`)}); !ok || e.StageInstanceUpdate == nil {
		t.Fatal("STAGE_INSTANCE_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "STAGE_INSTANCE_DELETE", Data: json.RawMessage(`{"id":"42","guild_id":"42","channel_id":"42","topic":"42","privacy_level":8,"guild_scheduled_event_id":"42"}`)}); !ok || e.StageInstanceDelete == nil {
		t.Fatal("STAGE_INSTANCE_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "SUBSCRIPTION_CREATE", Data: json.RawMessage(`{"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"}`)}); !ok || e.SubscriptionCreate == nil {
		t.Fatal("SUBSCRIPTION_CREATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "SUBSCRIPTION_UPDATE", Data: json.RawMessage(`{"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"}`)}); !ok || e.SubscriptionUpdate == nil {
		t.Fatal("SUBSCRIPTION_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "SUBSCRIPTION_DELETE", Data: json.RawMessage(`{"id":"42","user_id":"42","sku_ids":["42"],"entitlement_ids":["42"],"status":8,"current_period_start":"42","current_period_end":"42"}`)}); !ok || e.SubscriptionDelete == nil {
		t.Fatal("SUBSCRIPTION_DELETE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "USER_UPDATE", Data: json.RawMessage(`{"id":"42","username":"42","global_name":"42","avatar":"42","bot":true}`)}); !ok || e.UserUpdate == nil {
		t.Fatal("USER_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "VOICE_CHANNEL_START_TIME_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","voice_start_time":8}`)}); !ok || e.VoiceChannelStartTimeUpdate == nil {
		t.Fatal("VOICE_CHANNEL_START_TIME_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "VOICE_CHANNEL_STATUS_UPDATE", Data: json.RawMessage(`{"id":"42","guild_id":"42","status":"42"}`)}); !ok || e.VoiceChannelStatusUpdate == nil {
		t.Fatal("VOICE_CHANNEL_STATUS_UPDATE")
	}
	if e, ok := ParseDispatch(GatewayDispatch{Type: "WEBHOOKS_UPDATE", Data: json.RawMessage(`{"guild_id":"42","channel_id":"42"}`)}); !ok || e.WebhooksUpdate == nil {
		t.Fatal("WEBHOOKS_UPDATE")
	}
}
