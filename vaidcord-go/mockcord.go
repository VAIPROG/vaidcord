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
