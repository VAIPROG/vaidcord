package vaidcord

import (
	"strings"
	"testing"
)

func TestConfirm(t *testing.T) {
	p, err := Confirm("Join?", "room")
	if err != nil {
		t.Fatal(err)
	}
	buttons := p.Components[0]["components"].([]map[string]any)
	if buttons[0]["custom_id"] != "room:yes" || buttons[1]["custom_id"] != "room:no" {
		t.Fatal(buttons)
	}
	if _, err := Confirm("Join?", strings.Repeat("🎵", 49)); err == nil {
		t.Fatal("accepted long key")
	}
}
