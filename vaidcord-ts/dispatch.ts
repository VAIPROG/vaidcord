import { snowflake } from "./webhooks";

/** Gateway fields are partial because Discord may omit data based on intents. */
export interface DispatchMap {
  READY: { v?: number; user?: Record<string, unknown>; session_id?: string; resume_gateway_url?: string; guilds?: unknown[]; application?: Record<string, unknown>; };
  RESUMED: { session_id?: string; };
  RATE_LIMITED: { opcode: number; retry_after: number; meta: { guild_id?: string; nonce?: string; [key: string]: unknown } };
  APPLICATION_COMMAND_PERMISSIONS_UPDATE: { id?: string; application_id?: string; guild_id?: string; permissions?: unknown[]; };
  AUTO_MODERATION_RULE_CREATE: { id?: string; guild_id?: string; name?: string; creator_id?: string; event_type?: number; trigger_type?: number; enabled?: boolean; actions?: unknown[]; };
  AUTO_MODERATION_RULE_UPDATE: { id?: string; guild_id?: string; name?: string; creator_id?: string; event_type?: number; trigger_type?: number; enabled?: boolean; actions?: unknown[]; };
  AUTO_MODERATION_RULE_DELETE: { id?: string; guild_id?: string; name?: string; creator_id?: string; event_type?: number; trigger_type?: number; enabled?: boolean; actions?: unknown[]; };
  AUTO_MODERATION_ACTION_EXECUTION: { guild_id?: string; action?: Record<string, unknown>; rule_id?: string; user_id?: string; channel_id?: string; message_id?: string; content?: string; };
  CHANNEL_CREATE: { id?: string; guild_id?: string; type?: number; name?: string; parent_id?: string; topic?: string; position?: number; };
  CHANNEL_UPDATE: { id?: string; guild_id?: string; type?: number; name?: string; parent_id?: string; topic?: string; position?: number; };
  CHANNEL_DELETE: { id?: string; guild_id?: string; type?: number; name?: string; parent_id?: string; topic?: string; position?: number; };
  CHANNEL_INFO: { guild_id?: string; channels?: unknown[]; };
  CHANNEL_PINS_UPDATE: { guild_id?: string; channel_id?: string; last_pin_timestamp?: string; };
  THREAD_CREATE: { id?: string; guild_id?: string; parent_id?: string; owner_id?: string; name?: string; type?: number; thread_metadata?: Record<string, unknown>; };
  THREAD_UPDATE: { id?: string; guild_id?: string; parent_id?: string; owner_id?: string; name?: string; type?: number; thread_metadata?: Record<string, unknown>; };
  THREAD_DELETE: { id?: string; guild_id?: string; parent_id?: string; owner_id?: string; name?: string; type?: number; thread_metadata?: Record<string, unknown>; };
  THREAD_LIST_SYNC: { guild_id?: string; channel_ids?: string[]; threads?: unknown[]; members?: unknown[]; };
  THREAD_MEMBER_UPDATE: { id?: string; guild_id?: string; user_id?: string; join_timestamp?: string; flags?: number; };
  THREAD_MEMBERS_UPDATE: { id?: string; guild_id?: string; member_count?: number; added_members?: unknown[]; removed_member_ids?: string[]; };
  ENTITLEMENT_CREATE: { id?: string; sku_id?: string; application_id?: string; user_id?: string; guild_id?: string; type?: number; deleted?: boolean; consumed?: boolean; };
  ENTITLEMENT_UPDATE: { id?: string; sku_id?: string; application_id?: string; user_id?: string; guild_id?: string; type?: number; deleted?: boolean; consumed?: boolean; };
  ENTITLEMENT_DELETE: { id?: string; sku_id?: string; application_id?: string; user_id?: string; guild_id?: string; type?: number; deleted?: boolean; consumed?: boolean; };
  GUILD_CREATE: { id?: string; name?: string; owner_id?: string; icon?: string; roles?: unknown[]; channels?: unknown[]; };
  GUILD_UPDATE: { id?: string; name?: string; owner_id?: string; icon?: string; roles?: unknown[]; channels?: unknown[]; };
  GUILD_DELETE: { id?: string; unavailable?: boolean; };
  GUILD_AUDIT_LOG_ENTRY_CREATE: { guild_id?: string; id?: string; action_type?: number; user_id?: string; target_id?: string; reason?: string; };
  GUILD_BAN_ADD: { guild_id?: string; user?: Record<string, unknown>; };
  GUILD_BAN_REMOVE: { guild_id?: string; user?: Record<string, unknown>; };
  GUILD_EMOJIS_UPDATE: { guild_id?: string; emojis?: unknown[]; };
  GUILD_STICKERS_UPDATE: { guild_id?: string; stickers?: unknown[]; };
  GUILD_INTEGRATIONS_UPDATE: { guild_id?: string; };
  GUILD_MEMBER_ADD: { guild_id?: string; user?: Record<string, unknown>; nick?: string; roles?: string[]; joined_at?: string; pending?: boolean; };
  GUILD_MEMBER_REMOVE: { guild_id?: string; user?: Record<string, unknown>; };
  GUILD_MEMBER_UPDATE: { guild_id?: string; user?: Record<string, unknown>; nick?: string; roles?: string[]; joined_at?: string; pending?: boolean; };
  GUILD_MEMBERS_CHUNK: { guild_id?: string; members?: unknown[]; chunk_index?: number; chunk_count?: number; nonce?: string; not_found?: string[]; presences?: unknown[]; };
  GUILD_ROLE_CREATE: { guild_id?: string; role?: Record<string, unknown>; };
  GUILD_ROLE_UPDATE: { guild_id?: string; role?: Record<string, unknown>; };
  GUILD_ROLE_DELETE: { guild_id?: string; role_id?: string; };
  GUILD_SCHEDULED_EVENT_CREATE: { id?: string; guild_id?: string; channel_id?: string; name?: string; status?: number; scheduled_start_time?: string; scheduled_end_time?: string; };
  GUILD_SCHEDULED_EVENT_UPDATE: { id?: string; guild_id?: string; channel_id?: string; name?: string; status?: number; scheduled_start_time?: string; scheduled_end_time?: string; };
  GUILD_SCHEDULED_EVENT_DELETE: { id?: string; guild_id?: string; channel_id?: string; name?: string; status?: number; scheduled_start_time?: string; scheduled_end_time?: string; };
  GUILD_SCHEDULED_EVENT_USER_ADD: { guild_scheduled_event_id?: string; guild_id?: string; user_id?: string; };
  GUILD_SCHEDULED_EVENT_USER_REMOVE: { guild_scheduled_event_id?: string; guild_id?: string; user_id?: string; };
  GUILD_SOUNDBOARD_SOUND_CREATE: { guild_id?: string; sound_id?: string; name?: string; volume?: number; emoji_id?: string; emoji_name?: string; };
  GUILD_SOUNDBOARD_SOUND_UPDATE: { guild_id?: string; sound_id?: string; name?: string; volume?: number; emoji_id?: string; emoji_name?: string; };
  GUILD_SOUNDBOARD_SOUND_DELETE: { guild_id?: string; sound_id?: string; name?: string; volume?: number; emoji_id?: string; emoji_name?: string; };
  GUILD_SOUNDBOARD_SOUNDS_UPDATE: { guild_id?: string; soundboard_sounds?: unknown[]; };
  SOUNDBOARD_SOUNDS: { guild_id?: string; soundboard_sounds?: unknown[]; };
  INTEGRATION_CREATE: { id?: string; guild_id?: string; application_id?: string; name?: string; type?: string; enabled?: boolean; account?: Record<string, unknown>; };
  INTEGRATION_UPDATE: { id?: string; guild_id?: string; application_id?: string; name?: string; type?: string; enabled?: boolean; account?: Record<string, unknown>; };
  INTEGRATION_DELETE: { id?: string; guild_id?: string; application_id?: string; name?: string; type?: string; enabled?: boolean; account?: Record<string, unknown>; };
  INTERACTION_CREATE: { id?: string; type?: number; guild_id?: string; channel_id?: string; token?: string; application_id?: string; data?: Record<string, unknown>; member?: Record<string, unknown>; user?: Record<string, unknown>; };
  INVITE_CREATE: { guild_id?: string; channel_id?: string; code?: string; inviter?: Record<string, unknown>; max_age?: number; max_uses?: number; };
  INVITE_DELETE: { guild_id?: string; channel_id?: string; code?: string; inviter?: Record<string, unknown>; max_age?: number; max_uses?: number; };
  MESSAGE_CREATE: { id?: string; channel_id?: string; guild_id?: string; content?: string; author?: Record<string, unknown>; embeds?: unknown[]; attachments?: unknown[]; };
  MESSAGE_UPDATE: { id?: string; channel_id?: string; guild_id?: string; content?: string; author?: Record<string, unknown>; embeds?: unknown[]; attachments?: unknown[]; };
  MESSAGE_DELETE: { id?: string; channel_id?: string; guild_id?: string; content?: string; author?: Record<string, unknown>; embeds?: unknown[]; attachments?: unknown[]; };
  MESSAGE_DELETE_BULK: { ids?: string[]; guild_id?: string; channel_id?: string; };
  MESSAGE_REACTION_ADD: { guild_id?: string; channel_id?: string; message_id?: string; user_id?: string; emoji?: Record<string, unknown>; burst?: boolean; };
  MESSAGE_REACTION_REMOVE: { guild_id?: string; channel_id?: string; message_id?: string; user_id?: string; emoji?: Record<string, unknown>; burst?: boolean; };
  MESSAGE_REACTION_REMOVE_ALL: { guild_id?: string; channel_id?: string; message_id?: string; user_id?: string; emoji?: Record<string, unknown>; burst?: boolean; };
  MESSAGE_REACTION_REMOVE_EMOJI: { guild_id?: string; channel_id?: string; message_id?: string; user_id?: string; emoji?: Record<string, unknown>; burst?: boolean; };
  PRESENCE_UPDATE: { guild_id?: string; user?: Record<string, unknown>; status?: string; activities?: unknown[]; client_status?: Record<string, unknown>; };
  STAGE_INSTANCE_CREATE: { id?: string; guild_id?: string; channel_id?: string; topic?: string; privacy_level?: number; guild_scheduled_event_id?: string; };
  STAGE_INSTANCE_UPDATE: { id?: string; guild_id?: string; channel_id?: string; topic?: string; privacy_level?: number; guild_scheduled_event_id?: string; };
  STAGE_INSTANCE_DELETE: { id?: string; guild_id?: string; channel_id?: string; topic?: string; privacy_level?: number; guild_scheduled_event_id?: string; };
  SUBSCRIPTION_CREATE: { id?: string; user_id?: string; sku_ids?: string[]; entitlement_ids?: string[]; status?: number; current_period_start?: string; current_period_end?: string; };
  SUBSCRIPTION_UPDATE: { id?: string; user_id?: string; sku_ids?: string[]; entitlement_ids?: string[]; status?: number; current_period_start?: string; current_period_end?: string; };
  SUBSCRIPTION_DELETE: { id?: string; user_id?: string; sku_ids?: string[]; entitlement_ids?: string[]; status?: number; current_period_start?: string; current_period_end?: string; };
  TYPING_START: { guild_id?: string; channel_id?: string; user_id?: string; timestamp?: number; };
  USER_UPDATE: { id?: string; username?: string; global_name?: string; avatar?: string; bot?: boolean; };
  VOICE_CHANNEL_EFFECT_SEND: { guild_id?: string; user_id?: string; channel_id?: string; emoji?: Record<string, unknown>; sound_id?: unknown; };
  VOICE_CHANNEL_START_TIME_UPDATE: { id?: string; guild_id?: string; voice_start_time?: number; };
  VOICE_CHANNEL_STATUS_UPDATE: { id?: string; guild_id?: string; status?: string; };
  VOICE_STATE_UPDATE: { guild_id?: string; user_id?: string; channel_id?: string | null; session_id?: string; mute?: boolean; deaf?: boolean;
    self_mute?: boolean; self_deaf?: boolean; self_stream?: boolean; self_video?: boolean;
    suppress?: boolean; request_to_speak_timestamp?: string | null; };
  VOICE_SERVER_UPDATE: { guild_id?: string; token?: string; endpoint?: string | null; };
  WEBHOOKS_UPDATE: { guild_id?: string; channel_id?: string; };
  MESSAGE_POLL_VOTE_ADD: { guild_id?: string; channel_id?: string; user_id?: string; message_id?: string; answer_id?: number; };
  MESSAGE_POLL_VOTE_REMOVE: { guild_id?: string; channel_id?: string; user_id?: string; message_id?: string; answer_id?: number; };
}
export type DispatchName = keyof DispatchMap;

/** Interpret voice flags without treating a partial dispatch as a disconnect. */
export function voiceState(data: DispatchMap["VOICE_STATE_UPDATE"]) {
  const channelId = data.channel_id;
  if (channelId !== null) {
    if (channelId === undefined) throw new TypeError("Missing channel_id");
    snowflake(channelId);
  }
  for (const key of ["mute", "deaf", "self_mute", "self_deaf", "self_stream", "self_video", "suppress"] as const) {
    if (data[key] !== undefined && typeof data[key] !== "boolean")
      throw new TypeError("Invalid voice flag " + key);
  }
  return {
    channelId,
    left: channelId === null,
    isMuted: Boolean(data.mute || data.self_mute),
    isDeafened: Boolean(data.deaf || data.self_deaf),
  };
}
