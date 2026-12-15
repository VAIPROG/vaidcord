package vaidcord

import "context"

// MockCord keeps scenario commands on loopback even when a production client exists.
type MockCord struct{ api *Client }

func NewMockCord() *MockCord {
	config, _ := ConfigForMode("MOCK", "")
	return &MockCord{api: NewClient(config, nil)}
}

func (m *MockCord) API() *Client { return m.api }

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
