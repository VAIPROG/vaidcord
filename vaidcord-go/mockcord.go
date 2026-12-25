package vaidcord

import (
	"context"
	"errors"
	"strconv"
)

// MockCord keeps scenario commands on loopback even when a production client exists.
type MockCord struct {
	api   *Client
	botID string
}

func NewMockCord() *MockCord {
	config, _ := ConfigForMode("MOCK", "")
	return &MockCord{api: NewClient(config, nil), botID: "1"}
}

func (m *MockCord) API() *Client { return m.api }

func (m *MockCord) CreateGuild(ctx context.Context, name string) (string, error) {
	var result struct {
		ID string `json:"id"`
	}
	err := m.api.DoJSON(ctx, "POST", "/mock/guilds", map[string]string{"name": name}, &result)
	return result.ID, err
}

func (m *MockCord) SetBoosts(ctx context.Context, guild string, count uint32) (map[string]any, error) {
	if !validID(guild) {
		return nil, errors.New("invalid guild ID")
	}
	var result map[string]any
	err := m.api.DoJSON(ctx, "PUT", "/mock/guilds/"+guild+"/boosts", map[string]uint32{"count": count}, &result)
	return result, err
}

func (m *MockCord) CreateVoiceChannel(ctx context.Context, guild, name string) (string, error) {
	if !validID(guild) {
		return "", errors.New("invalid guild ID")
	}
	row, err := m.api.CreateGuildChannel(ctx, guild, map[string]any{"name": name, "type": 2})
	if err != nil {
		return "", err
	}
	id, ok := row["id"].(string)
	if !ok {
		return "", errors.New("missing channel ID")
	}
	return id, nil
}

func (m *MockCord) InjectMessage(ctx context.Context, channel, user, content string) (Message, error) {
	var message Message
	err := m.api.DoJSON(ctx, "POST", "/mock/messages", map[string]string{"channel_id": channel, "user_id": user, "content": content}, &message)
	return message, err
}

func (m *MockCord) ResetChannel(ctx context.Context, channel string) (int, error) {
	var result struct {
		Removed int `json:"removed"`
	}
	err := m.api.DoJSON(ctx, "POST", "/mock/reset", map[string]string{"channel_id": channel}, &result)
	return result.Removed, err
}

// Events returns the latest inspector entries, newest first.
func (m *MockCord) Events(ctx context.Context) ([]map[string]any, error) {
	var events []map[string]any
	err := m.api.DoJSON(ctx, "GET", "/mock/events", nil, &events)
	return events, err
}

func (m *MockCord) fault(ctx context.Context, body map[string]any) error {
	var result map[string]any
	return m.api.DoJSON(ctx, "POST", "/mock/fault", body, &result)
}

// DropConnection drops current Gateway sockets or the next identified session.
func (m *MockCord) DropConnection(ctx context.Context, onConnect bool) error {
	return m.fault(ctx, map[string]any{"kind": "drop_connection", "next": onConnect})
}

func (m *MockCord) HTTPError(ctx context.Context, status int) error {
	return m.fault(ctx, map[string]any{"kind": "http_error", "status": status})
}

func (m *MockCord) ClearFaults(ctx context.Context) error {
	return m.fault(ctx, map[string]any{"kind": "clear"})
}

// StateReport is one observed FSM step without the conversation data.
type StateReport struct {
	ChannelID string   `json:"channel_id"`
	MessageID string   `json:"message_id"`
	GuildID   string   `json:"guild_id"`
	UserID    string   `json:"user_id"`
	Scope     FSMScope `json:"scope"`
	Before    *string  `json:"before"`
	After     *string  `json:"after"`
}

func (m *MockCord) States(ctx context.Context) ([]StateReport, error) {
	var rows []StateReport
	err := m.api.DoJSON(ctx, "GET", "/mock/fsm", nil, &rows)
	return rows, err
}

// ReportState records state labels for a stored guest message. Use nil for idle.
func (m *MockCord) ReportState(ctx context.Context, message Message, scope FSMScope, before, after *string) (StateReport, error) {
	var row StateReport
	body := map[string]any{"message_id": message.ID, "channel_id": message.ChannelID, "scope": scope, "before": before, "after": after}
	err := m.api.DoJSON(ctx, "POST", "/mock/fsm", body, &row)
	return row, err
}

func (m *MockCord) IndexPending(ctx context.Context, count, retryAfter int) error {
	return m.fault(ctx, map[string]any{"kind": "index_pending", "count": count, "retry_after": retryAfter})
}

// ClickButton dispatches a component interaction as a test user.
func (m *MockCord) ClickButton(ctx context.Context, channel, message, customID, user string) (Interaction, error) {
	var result Interaction
	err := m.api.DoJSON(ctx, "POST", "/mock/click", map[string]string{
		"channel_id": channel, "message_id": message, "custom_id": customID, "user_id": user,
	}, &result)
	return result, err
}

// SetProfile patches a local profile. Set avatar or bio to nil to clear it.
func (m *MockCord) SetProfile(ctx context.Context, user string, fields map[string]any) (map[string]any, error) {
	var result map[string]any
	if id, err := strconv.ParseUint(user, 10, 64); err != nil || id == 0 || user[0] == '0' {
		return nil, errors.New("expected a user ID")
	}
	err := m.api.DoJSON(ctx, "PATCH", "/mock/users/"+user, fields, &result)
	return result, err
}

// Webhook returns the local incoming webhook for channel 123.
func (m *MockCord) Webhook() WebhookClient { return m.api.Webhook("7", "mock-hook") }

// WaitForReply waits up to five seconds for the first bot message after prompt.
// Pass a shorter context deadline to stop earlier.
func (m *MockCord) WaitForReply(ctx context.Context, prompt Message) (Message, error) {
	var result Message
	err := m.api.DoJSON(ctx, "POST", "/mock/wait", map[string]any{
		"channel_id": prompt.ChannelID, "after": prompt.ID, "author_id": m.botID, "timeout_ms": 5000,
	}, &result)
	return result, err
}

// Ask injects a guest command and waits for a connected local bot.
func (m *MockCord) Ask(ctx context.Context, channel, user, content string) (Message, error) {
	prompt, err := m.InjectMessage(ctx, channel, user, content)
	if err != nil {
		return Message{}, err
	}
	return m.WaitForReply(ctx, prompt)
}

// SuperReact sets or removes a synthetic user's burst reaction. Safe to retry.
func (m *MockCord) SuperReact(ctx context.Context, channel, message, user, emoji string, present bool) error {
	return m.api.DoJSON(ctx, "POST", "/mock/reaction", map[string]any{
		"channel_id": channel, "message_id": message, "user_id": user, "emoji": emoji, "burst": true, "present": present,
	}, nil)
}

// CreateBot registers an independent identity on this loopback server.
func (m *MockCord) CreateBot(ctx context.Context, name string) (*MockCord, error) {
	var user User
	if err := m.api.DoJSON(ctx, "POST", "/mock/bots", map[string]string{"username": name}, &user); err != nil {
		return nil, err
	}
	if !validID(user.ID) {
		return nil, errors.New("invalid bot ID")
	}
	config, _ := ConfigForMode("MOCK", "")
	config.Token = "local-" + user.ID
	return &MockCord{api: NewClient(config, nil), botID: user.ID}, nil
}

func (m *MockCord) CreateChannel(ctx context.Context, name string) (string, error) {
	data, err := m.api.CreateGuildChannel(ctx, "999", map[string]any{"name": name, "type": 0})
	if err != nil {
		return "", err
	}
	id, _ := data["id"].(string)
	if !validID(id) {
		return "", errors.New("invalid channel ID")
	}
	return id, nil
}

// Config returns the loopback credentials for constructing a Gateway bot.
func (m *MockCord) Config() Config { return m.api.config }
