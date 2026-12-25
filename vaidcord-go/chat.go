package vaidcord

import (
	"context"
	"errors"
)

// Chat binds one channel and keeps the client's transport and rate limits.
type Chat struct {
	client  *Client
	channel string
}

func (c *Client) Chat(channelID string) Chat { return Chat{c, channelID} }

var errChatID = errors.New("invalid Discord channel or message ID")

func (c Chat) valid(id string) bool { return validID(c.channel) && validID(id) }
func chatText(content string) MessagePayload {
	return MessagePayload{Content: content, AllowedMentions: map[string]any{"parse": []string{}, "replied_user": false}}
}
func (c Chat) Say(ctx context.Context, text string) (Message, error) {
	if !validID(c.channel) {
		return Message{}, errChatID
	}
	return c.client.SendMessage(ctx, c.channel, chatText(text))
}
func (c Chat) Reply(ctx context.Context, id, text string) (Message, error) {
	if !c.valid(id) {
		return Message{}, errChatID
	}
	body := chatText(text)
	body.MessageRef = &MessageReference{MessageID: id}
	return c.client.SendMessage(ctx, c.channel, body)
}
func (c Chat) Edit(ctx context.Context, id, text string) (Message, error) {
	if !c.valid(id) {
		return Message{}, errChatID
	}
	return c.client.EditMessage(ctx, c.channel, id, chatText(text))
}
func (c Chat) Get(ctx context.Context, id string) (Message, error) {
	if !c.valid(id) {
		return Message{}, errChatID
	}
	return c.client.GetMessage(ctx, c.channel, id)
}
func (c Chat) Typing(ctx context.Context) error {
	if !validID(c.channel) {
		return errChatID
	}
	return c.client.TriggerTyping(ctx, c.channel)
}
func (c Chat) React(ctx context.Context, id, emoji string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.CreateReaction(ctx, c.channel, id, emoji)
}
func (c Chat) SuperReact(ctx context.Context, id, emoji string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.CreateSuperReaction(ctx, c.channel, id, emoji)
}

// Unreact removes both kinds of the caller's vote on this emoji.
func (c Chat) Unreact(ctx context.Context, id, emoji string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.DeleteOwnReaction(ctx, c.channel, id, emoji)
}
func (c Chat) Pin(ctx context.Context, id string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.PinChannelMessage(ctx, c.channel, id)
}
func (c Chat) Unpin(ctx context.Context, id string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.UnpinChannelMessage(ctx, c.channel, id)
}
func (c Chat) Delete(ctx context.Context, id string) error {
	if !c.valid(id) {
		return errChatID
	}
	return c.client.DeleteMessage(ctx, c.channel, id)
}
