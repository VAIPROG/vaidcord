package vaidcord

import "testing"

func TestSelectIntents(t *testing.T) {
	mask := SelectIntents(IntentGuilds, IntentGuildMessages, IntentMessageContent, IntentGuilds)
	if IntentsTextCommands != 33281 || IntentsTextCommands != mask || SelectIntents() != 0 {
		t.Fatalf("unexpected mask %d", mask)
	}
}
