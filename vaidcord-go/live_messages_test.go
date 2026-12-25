package vaidcord

import (
	"context"
	"os"
	"strings"
	"testing"
	"time"
)

func TestLiveMessages(t *testing.T) {
	room, guild, name := os.Getenv("VAIDCORD_LIVE_ROOM"), os.Getenv("VAIDCORD_LIVE_GUILD"), os.Getenv("VAIDCORD_LIVE_NAME")
	if !validID(room) || !validID(guild) || !strings.HasPrefix(name, "vc-check-") {
		t.Skip("run tools/live/run.py")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second)
	defer cancel()
	c := NewClient(Config{Token: os.Getenv("DISCORD_BOT_TOKEN")}, nil)
	ch, err := c.FetchChannel(ctx, room)
	if err != nil || ch.GuildID != guild || ch.Name != name {
		t.Fatal("wrong room", err)
	}
	m, err := c.SendMessage(ctx, room, MessagePayload{Content: "Go"})
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := c.DeleteMessage(ctx, room, m.ID); err != nil {
			t.Error(err)
		}
	}()
	if _, err = c.EditMessage(ctx, room, m.ID, MessagePayload{Content: "Go OK"}); err != nil {
		t.Fatal(err)
	}
	updated, err := c.GetMessage(ctx, room, m.ID)
	if err != nil || updated.Content != "Go OK" {
		t.Fatal("edit failed", err)
	}
	if err = c.CreateReaction(ctx, room, m.ID, "✅"); err != nil {
		t.Fatal(err)
	}
	if err = c.DeleteOwnReaction(ctx, room, m.ID, "✅"); err != nil {
		t.Fatal(err)
	}
}
