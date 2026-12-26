package vaidcord

import (
	"context"
	"encoding/json"
	"net/http"
)

// BotConfig configures the high-level Bot facade.
type BotConfig struct {
	Config
	// Intents defaults to IntentsDefault | IntentMessageContent.
	Intents Intents
	// Presence, when set, is embedded into the IDENTIFY payload.
	Presence *PresenceUpdate
}

// BotOption customises a Bot at construction time.
type BotOption func(*Bot)

// WithHTTPClient injects a custom *http.Client for the REST layer.
func WithHTTPClient(httpClient *http.Client) BotOption {
	return func(b *Bot) { b.httpClient = httpClient }
}

// WithDispatcher replaces the internally-created Dispatcher.
func WithDispatcher(dispatcher *Dispatcher) BotOption {
	return func(b *Bot) {
		if dispatcher != nil {
			b.dispatcher = dispatcher
		}
	}
}

// WithBotErrorHandler installs the handler-error callback on the internal
// dispatcher.
func WithBotErrorHandler(handler ErrorHandler) BotOption {
	return func(b *Bot) { b.errorHandler = handler }
}

// Bot is the high-level facade: it owns the gateway connection and the REST
// client, parses gateway dispatches into typed events, and feeds them to the
// Dispatcher.
//
//	bot := vaidcord.NewBot(vaidcord.BotConfig{Config: vaidcord.Config{Token: token}})
//	bot.Include(router)
//	if err := bot.Run(ctx); err != nil { ... }
type Bot struct {
	logger       *Logger
	config       BotConfig
	httpClient   *http.Client
	errorHandler ErrorHandler
	client       *Client
	gateway      *Gateway
	dispatcher   *Dispatcher
}

// NewBot builds a Bot from config; zero-value fields fall back to defaults.
func NewBot(config BotConfig, options ...BotOption) *Bot {
	if config.Intents == 0 {
		config.Intents = IntentsDefault | IntentMessageContent
	}
	bot := &Bot{config: config}
	for _, option := range options {
		option(bot)
	}
	if bot.dispatcher == nil {
		if bot.errorHandler != nil {
			bot.dispatcher = NewDispatcher(WithErrorHandler(bot.errorHandler))
		} else {
			bot.dispatcher = NewDispatcher()
		}
	} else if bot.errorHandler != nil {
		bot.dispatcher.errorHandler = bot.errorHandler
	}
	bot.client = NewClient(config.Config, bot.httpClient)
	gatewayOptions := []GatewayOption{WithGatewayLogger(bot.logger)}
	if config.Presence != nil {
		gatewayOptions = append(gatewayOptions, WithGatewayPresence(*config.Presence))
	}
	bot.gateway = NewGateway(bot.client, config.Intents, gatewayOptions...)
	return bot
}

// API exposes the REST client.
func (b *Bot) API() *Client { return b.client }

// Gateway exposes the underlying gateway (presence updates, member requests,
// voice state updates).
func (b *Bot) Gateway() *Gateway { return b.gateway }

// Dispatcher exposes the underlying dispatcher.
func (b *Bot) Dispatcher() *Dispatcher { return b.dispatcher }

// Include registers routers on the internal dispatcher.
func (b *Bot) Include(routers ...*Router) {
	b.dispatcher.Include(routers...)
}

// Run connects to the gateway and dispatches events until ctx is cancelled
// or the connection fails fatally.
func (b *Bot) Run(ctx context.Context) error {
	return b.gateway.Run(ctx, func(ctx context.Context, dispatch GatewayDispatch) {
		event, ok := ParseDispatch(dispatch)
		if !ok {
			return
		}
		// Handler errors are already routed through the dispatcher's error
		// handler; a single failing handler must not kill the connection.
		_ = b.dispatcher.Dispatch(ctx, event)
	})
}

// ParseDispatch converts a raw op 0 gateway frame into a typed Event. The
// second return value is false when the payload could not be decoded.
func ParseDispatch(dispatch GatewayDispatch) (Event, bool) {
	event := Event{Type: EventType(dispatch.Type), Raw: dispatch.Data}
	// Keep raw dispatches usable if a newly introduced payload cannot be decoded.
	switch event.Type {
	case EventResumed:
		event.Resumed = decodeUpdate[ResumedDispatch](dispatch.Data)
	case EventRateLimited:
		event.RateLimited = decodeUpdate[RateLimitedDispatch](dispatch.Data)
	case EventApplicationCommandPermissionsUpdate:
		event.ApplicationCommandPermissionsUpdate = decodeUpdate[ApplicationCommandPermissionsUpdateDispatch](dispatch.Data)
	case EventAutoModerationRuleCreate:
		event.AutoModerationRuleCreate = decodeUpdate[AutoModerationRuleCreateDispatch](dispatch.Data)
	case EventAutoModerationRuleUpdate:
		event.AutoModerationRuleUpdate = decodeUpdate[AutoModerationRuleUpdateDispatch](dispatch.Data)
	case EventAutoModerationRuleDelete:
		event.AutoModerationRuleDelete = decodeUpdate[AutoModerationRuleDeleteDispatch](dispatch.Data)
	case EventAutoModerationActionExecution:
		event.AutoModerationActionExecution = decodeUpdate[AutoModerationActionExecutionDispatch](dispatch.Data)
	case EventChannelCreate:
		event.ChannelCreate = decodeUpdate[ChannelCreateDispatch](dispatch.Data)
	case EventChannelUpdate:
		event.ChannelUpdate = decodeUpdate[ChannelUpdateDispatch](dispatch.Data)
	case EventChannelDelete:
		event.ChannelDelete = decodeUpdate[ChannelDeleteDispatch](dispatch.Data)
	case EventChannelInfo:
		event.ChannelInfo = decodeUpdate[ChannelInfoDispatch](dispatch.Data)
	case EventChannelPinsUpdate:
		event.ChannelPinsUpdate = decodeUpdate[ChannelPinsUpdateDispatch](dispatch.Data)
	case EventThreadCreate:
		event.ThreadCreate = decodeUpdate[ThreadCreateDispatch](dispatch.Data)
	case EventThreadUpdate:
		event.ThreadUpdate = decodeUpdate[ThreadUpdateDispatch](dispatch.Data)
	case EventThreadDelete:
		event.ThreadDelete = decodeUpdate[ThreadDeleteDispatch](dispatch.Data)
	case EventThreadListSync:
		event.ThreadListSync = decodeUpdate[ThreadListSyncDispatch](dispatch.Data)
	case EventThreadMemberUpdate:
		event.ThreadMemberUpdate = decodeUpdate[ThreadMemberUpdateDispatch](dispatch.Data)
	case EventThreadMembersUpdate:
		event.ThreadMembersUpdate = decodeUpdate[ThreadMembersUpdateDispatch](dispatch.Data)
	case EventEntitlementCreate:
		event.EntitlementCreate = decodeUpdate[EntitlementCreateDispatch](dispatch.Data)
	case EventEntitlementUpdate:
		event.EntitlementUpdate = decodeUpdate[EntitlementUpdateDispatch](dispatch.Data)
	case EventEntitlementDelete:
		event.EntitlementDelete = decodeUpdate[EntitlementDeleteDispatch](dispatch.Data)
	case EventGuildUpdate:
		event.GuildUpdate = decodeUpdate[GuildUpdateDispatch](dispatch.Data)
	case EventGuildDelete:
		event.GuildDelete = decodeUpdate[GuildDeleteDispatch](dispatch.Data)
	case EventGuildAuditLogEntryCreate:
		event.GuildAuditLogEntryCreate = decodeUpdate[GuildAuditLogEntryCreateDispatch](dispatch.Data)
	case EventGuildBanAdd:
		event.GuildBanAdd = decodeUpdate[GuildBanAddDispatch](dispatch.Data)
	case EventGuildBanRemove:
		event.GuildBanRemove = decodeUpdate[GuildBanRemoveDispatch](dispatch.Data)
	case EventGuildEmojisUpdate:
		event.GuildEmojisUpdate = decodeUpdate[GuildEmojisUpdateDispatch](dispatch.Data)
	case EventGuildStickersUpdate:
		event.GuildStickersUpdate = decodeUpdate[GuildStickersUpdateDispatch](dispatch.Data)
	case EventGuildIntegrationsUpdate:
		event.GuildIntegrationsUpdate = decodeUpdate[GuildIntegrationsUpdateDispatch](dispatch.Data)
	case EventGuildMemberAdd:
		event.GuildMemberAdd = decodeUpdate[GuildMemberAddDispatch](dispatch.Data)
	case EventGuildMemberRemove:
		event.GuildMemberRemove = decodeUpdate[GuildMemberRemoveDispatch](dispatch.Data)
	case EventGuildMemberUpdate:
		event.GuildMemberUpdate = decodeUpdate[GuildMemberUpdateDispatch](dispatch.Data)
	case EventGuildMembersChunk:
		event.GuildMembersChunk = decodeUpdate[GuildMembersChunkDispatch](dispatch.Data)
	case EventGuildRoleCreate:
		event.GuildRoleCreate = decodeUpdate[GuildRoleCreateDispatch](dispatch.Data)
	case EventGuildRoleUpdate:
		event.GuildRoleUpdate = decodeUpdate[GuildRoleUpdateDispatch](dispatch.Data)
	case EventGuildRoleDelete:
		event.GuildRoleDelete = decodeUpdate[GuildRoleDeleteDispatch](dispatch.Data)
	case EventGuildScheduledEventCreate:
		event.GuildScheduledEventCreate = decodeUpdate[GuildScheduledEventCreateDispatch](dispatch.Data)
	case EventGuildScheduledEventUpdate:
		event.GuildScheduledEventUpdate = decodeUpdate[GuildScheduledEventUpdateDispatch](dispatch.Data)
	case EventGuildScheduledEventDelete:
		event.GuildScheduledEventDelete = decodeUpdate[GuildScheduledEventDeleteDispatch](dispatch.Data)
	case EventGuildScheduledEventUserAdd:
		event.GuildScheduledEventUserAdd = decodeUpdate[GuildScheduledEventUserAddDispatch](dispatch.Data)
	case EventGuildScheduledEventUserRemove:
		event.GuildScheduledEventUserRemove = decodeUpdate[GuildScheduledEventUserRemoveDispatch](dispatch.Data)
	case EventGuildSoundboardSoundCreate:
		event.GuildSoundboardSoundCreate = decodeUpdate[GuildSoundboardSoundCreateDispatch](dispatch.Data)
	case EventGuildSoundboardSoundUpdate:
		event.GuildSoundboardSoundUpdate = decodeUpdate[GuildSoundboardSoundUpdateDispatch](dispatch.Data)
	case EventGuildSoundboardSoundDelete:
		event.GuildSoundboardSoundDelete = decodeUpdate[GuildSoundboardSoundDeleteDispatch](dispatch.Data)
	case EventGuildSoundboardSoundsUpdate:
		event.GuildSoundboardSoundsUpdate = decodeUpdate[GuildSoundboardSoundsUpdateDispatch](dispatch.Data)
	case EventSoundboardSounds:
		event.SoundboardSounds = decodeUpdate[SoundboardSoundsDispatch](dispatch.Data)
	case EventIntegrationCreate:
		event.IntegrationCreate = decodeUpdate[IntegrationCreateDispatch](dispatch.Data)
	case EventIntegrationUpdate:
		event.IntegrationUpdate = decodeUpdate[IntegrationUpdateDispatch](dispatch.Data)
	case EventIntegrationDelete:
		event.IntegrationDelete = decodeUpdate[IntegrationDeleteDispatch](dispatch.Data)
	case EventInviteCreate:
		event.InviteCreate = decodeUpdate[InviteCreateDispatch](dispatch.Data)
	case EventInviteDelete:
		event.InviteDelete = decodeUpdate[InviteDeleteDispatch](dispatch.Data)
	case EventPresenceUpdate:
		event.PresenceUpdate = decodeUpdate[PresenceUpdateDispatch](dispatch.Data)
	case EventStageInstanceCreate:
		event.StageInstanceCreate = decodeUpdate[StageInstanceCreateDispatch](dispatch.Data)
	case EventStageInstanceUpdate:
		event.StageInstanceUpdate = decodeUpdate[StageInstanceUpdateDispatch](dispatch.Data)
	case EventStageInstanceDelete:
		event.StageInstanceDelete = decodeUpdate[StageInstanceDeleteDispatch](dispatch.Data)
	case EventSubscriptionCreate:
		event.SubscriptionCreate = decodeUpdate[SubscriptionCreateDispatch](dispatch.Data)
	case EventSubscriptionUpdate:
		event.SubscriptionUpdate = decodeUpdate[SubscriptionUpdateDispatch](dispatch.Data)
	case EventSubscriptionDelete:
		event.SubscriptionDelete = decodeUpdate[SubscriptionDeleteDispatch](dispatch.Data)
	case EventUserUpdate:
		event.UserUpdate = decodeUpdate[UserUpdateDispatch](dispatch.Data)
	case EventVoiceChannelStartTimeUpdate:
		event.VoiceChannelStartTimeUpdate = decodeUpdate[VoiceChannelStartTimeUpdateDispatch](dispatch.Data)
	case EventVoiceChannelStatusUpdate:
		event.VoiceChannelStatusUpdate = decodeUpdate[VoiceChannelStatusUpdateDispatch](dispatch.Data)
	case EventWebhooksUpdate:
		event.WebhooksUpdate = decodeUpdate[WebhooksUpdateDispatch](dispatch.Data)

	case EventReactionAdd, EventReactionRemove:
		event.Reaction = decodeUpdate[Reaction](dispatch.Data)
	case EventReactionRemoveAll, EventReactionRemoveEmoji:
		event.ReactionClear = decodeUpdate[ReactionClear](dispatch.Data)
	case EventPollVoteAdd, EventPollVoteRemove:
		event.PollVote = decodeUpdate[PollVote](dispatch.Data)
	case EventVoiceStateUpdate:
		event.VoiceState = decodeUpdate[VoiceStateUpdate](dispatch.Data)
	case EventVoiceServerUpdate:
		event.VoiceServer = decodeUpdate[VoiceServerUpdate](dispatch.Data)
	case EventVoiceChannelEffect:
		event.VoiceEffect = decodeUpdate[VoiceChannelEffect](dispatch.Data)
	case EventTypingStart:
		event.Typing = decodeUpdate[TypingStart](dispatch.Data)
	case EventMessageDeleteBulk:
		event.BulkDeleted = decodeUpdate[BulkDeletedMessages](dispatch.Data)
	case EventReady:
		var ready ReadyEvent
		if err := json.Unmarshal(dispatch.Data, &ready); err != nil {
			return event, false
		}
		var application struct {
			Application struct {
				ID string `json:"id"`
			} `json:"application"`
		}
		if json.Unmarshal(dispatch.Data, &application) == nil {
			ready.ApplicationID = application.Application.ID
		}
		event.Ready = &ready
	case EventMessageCreate, EventMessageUpdate:
		var message Message
		if err := json.Unmarshal(dispatch.Data, &message); err != nil {
			return event, false
		}
		event.Message = &message
	case EventMessageDelete:
		var deleted DeletedMessage
		if err := json.Unmarshal(dispatch.Data, &deleted); err != nil {
			return event, false
		}
		event.Deleted = &deleted
	case EventGuildCreate:
		var guild Guild
		if err := json.Unmarshal(dispatch.Data, &guild); err != nil {
			return event, false
		}
		event.Guild = &guild
	case EventInteractionCreate:
		var interaction Interaction
		if err := json.Unmarshal(dispatch.Data, &interaction); err != nil {
			return event, false
		}
		event.Interaction = &interaction
	}
	return event, true
}

func decodeUpdate[T any](data json.RawMessage) *T {
	var value *T
	if json.Unmarshal(data, &value) != nil {
		return nil
	}
	return value
}
