package vaidcord

import (
	"context"
	"errors"
	"strings"
	"unicode/utf8"
)

// CreateForum creates a list or gallery with named tags.
func (c *Client) CreateForum(ctx context.Context, guildID, name string, tags []string, gallery bool) (map[string]any, error) {
	if !validID(guildID) || len(tags) > 20 {
		return nil, errors.New("expected a guild ID and at most 20 tags")
	}
	layout := 1
	if gallery {
		layout = 2
	}
	available := make([]map[string]string, len(tags))
	for i, tag := range tags {
		if strings.TrimSpace(tag) == "" || utf8.RuneCountInString(tag) > 20 {
			return nil, errors.New("expected a tag of 1–20 characters")
		}
		available[i] = map[string]string{"name": tag}
	}
	return c.CreateGuildChannel(ctx, guildID, map[string]any{"name": name, "type": 15, "available_tags": available, "default_forum_layout": layout})
}

// ForumPost starts a thread with mentions disabled in its first message.
func (c *Client) ForumPost(ctx context.Context, channelID, title, content string, tagIDs ...string) (map[string]any, error) {
	if !validID(channelID) || len(tagIDs) > 5 {
		return nil, errors.New("expected a channel ID and at most five tags")
	}
	for _, id := range tagIDs {
		if !validID(id) {
			return nil, errors.New("invalid tag ID")
		}
	}
	body := map[string]any{"name": title, "applied_tags": append([]string{}, tagIDs...),
		"message": map[string]any{"content": content, "allowed_mentions": map[string]any{"parse": []string{}}}}
	var out map[string]any
	err := c.DoJSON(ctx, "POST", "/channels/"+channelID+"/threads", body, &out)
	return out, err
}
