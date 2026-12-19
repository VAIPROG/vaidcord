package vaidcord

import (
	"errors"
	"strings"
	"unicode/utf16"
)

// Confirm builds a prompt with key:yes and key:no buttons and suppresses mentions.
func Confirm(text, key string) (MessagePayload, error) {
	if strings.TrimSpace(key) == "" || len(utf16.Encode([]rune(key))) > 96 {
		return MessagePayload{}, errors.New("expected a key of 1–96 UTF-16 units")
	}
	buttons := []map[string]any{
		{"type": 2, "label": "Confirm", "style": 3, "custom_id": key + ":yes"},
		{"type": 2, "label": "Cancel", "style": 2, "custom_id": key + ":no"},
	}
	return MessagePayload{Content: text, Components: []map[string]any{{"type": 1, "components": buttons}}, AllowedMentions: map[string]any{"parse": []string{}}}, nil
}
