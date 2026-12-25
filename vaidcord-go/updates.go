package vaidcord

import (
	"encoding/json"
	"errors"
)

const (
	EventReactionAdd         EventType = "MESSAGE_REACTION_ADD"
	EventReactionRemove      EventType = "MESSAGE_REACTION_REMOVE"
	EventReactionRemoveAll   EventType = "MESSAGE_REACTION_REMOVE_ALL"
	EventReactionRemoveEmoji EventType = "MESSAGE_REACTION_REMOVE_EMOJI"
	EventMessageDeleteBulk   EventType = "MESSAGE_DELETE_BULK"
	EventTypingStart         EventType = "TYPING_START"
	EventVoiceStateUpdate    EventType = "VOICE_STATE_UPDATE"
	EventVoiceServerUpdate   EventType = "VOICE_SERVER_UPDATE"
	EventVoiceChannelEffect  EventType = "VOICE_CHANNEL_EFFECT_SEND"
	EventPollVoteAdd         EventType = "MESSAGE_POLL_VOTE_ADD"
	EventPollVoteRemove      EventType = "MESSAGE_POLL_VOTE_REMOVE"
)

type Reaction struct {
	UserID          string   `json:"user_id"`
	ChannelID       string   `json:"channel_id"`
	MessageID       string   `json:"message_id"`
	GuildID         string   `json:"guild_id"`
	MessageAuthorID string   `json:"message_author_id"`
	Emoji           Emoji    `json:"emoji"`
	Burst           bool     `json:"burst"`
	Type            int      `json:"type"`
	BurstColors     []string `json:"burst_colors"`
}

func (r Reaction) IsSuper() bool { return r.Burst || r.Type == 1 }

type ReactionClear struct {
	GuildID   string `json:"guild_id"`
	ChannelID string `json:"channel_id"`
	MessageID string `json:"message_id"`
	Emoji     *Emoji `json:"emoji"`
}

type PollVote struct {
	GuildID   string `json:"guild_id"`
	ChannelID string `json:"channel_id"`
	MessageID string `json:"message_id"`
	UserID    string `json:"user_id"`
	AnswerID  int    `json:"answer_id"`
}

type TypingStart struct {
	GuildID   string `json:"guild_id"`
	ChannelID string `json:"channel_id"`
	UserID    string `json:"user_id"`
	Timestamp int64  `json:"timestamp"`
}

type VoiceStateUpdate struct {
	GuildID                 string  `json:"guild_id"`
	ChannelID               *string `json:"channel_id"`
	UserID                  string  `json:"user_id"`
	SessionID               string  `json:"session_id"`
	Deaf                    bool    `json:"deaf"`
	Mute                    bool    `json:"mute"`
	SelfDeaf                bool    `json:"self_deaf"`
	SelfMute                bool    `json:"self_mute"`
	SelfStream              bool    `json:"self_stream"`
	SelfVideo               bool    `json:"self_video"`
	Suppress                bool    `json:"suppress"`
	RequestToSpeakTimestamp *string `json:"request_to_speak_timestamp"`
}

// UnmarshalJSON distinguishes an explicit disconnect from an incomplete update.
func (v *VoiceStateUpdate) UnmarshalJSON(data []byte) error {
	type state VoiceStateUpdate
	var decoded state
	fields := struct {
		*state
		Channel json.RawMessage `json:"channel_id"`
	}{state: &decoded}
	if err := json.Unmarshal(data, &fields); err != nil {
		return err
	}
	if len(fields.Channel) == 0 {
		return errors.New("voice state missing channel_id")
	}
	if err := json.Unmarshal(fields.Channel, &decoded.ChannelID); err != nil {
		return err
	}
	if decoded.ChannelID != nil && !validID(*decoded.ChannelID) {
		return errors.New("invalid voice channel ID")
	}
	*v = VoiceStateUpdate(decoded)
	return nil
}

func (v VoiceStateUpdate) Left() bool       { return v.ChannelID == nil }
func (v VoiceStateUpdate) IsMuted() bool    { return v.Mute || v.SelfMute }
func (v VoiceStateUpdate) IsDeafened() bool { return v.Deaf || v.SelfDeaf }

type VoiceServerUpdate struct {
	GuildID  string  `json:"guild_id"`
	Endpoint *string `json:"endpoint"`
	Token    string  `json:"token"`
}

func (v VoiceServerUpdate) String() string   { return "VoiceServerUpdate(guild=" + v.GuildID + ")" }
func (v VoiceServerUpdate) GoString() string { return v.String() }

type VoiceChannelEffect struct {
	GuildID       string      `json:"guild_id"`
	ChannelID     string      `json:"channel_id"`
	UserID        string      `json:"user_id"`
	Emoji         *Emoji      `json:"emoji"`
	AnimationType *int        `json:"animation_type"`
	AnimationID   *int        `json:"animation_id"`
	SoundID       json.Number `json:"sound_id"`
	SoundVolume   *float64    `json:"sound_volume"`
}

// ReactionEmoji matches an exact Unicode sequence or a custom emoji's decimal ID.
func ReactionEmoji(key string) Filter {
	return func(e Event) bool {
		if e.Reaction == nil {
			return false
		}
		emoji := e.Reaction.Emoji
		if emoji.ID != nil {
			return *emoji.ID == key
		}
		return emoji.Name != nil && *emoji.Name == key
	}
}

func (r *Router) OnReaction(key string) *RouteBuilder {
	return r.On(EventReactionAdd, ReactionEmoji(key))
}
func (r *Router) OnSuperReaction(key string) *RouteBuilder {
	return r.On(EventReactionAdd, ReactionEmoji(key), func(e Event) bool { return e.Reaction != nil && e.Reaction.IsSuper() })
}
func (r *Router) OnReactionRemove(key string) *RouteBuilder {
	return r.On(EventReactionRemove, ReactionEmoji(key))
}

func (r *Router) OnResumed() *RouteBuilder     { return r.On(EventResumed) }
func (r *Router) OnRateLimited() *RouteBuilder { return r.On(EventRateLimited) }
