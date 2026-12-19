package vaidcord

import (
	"context"
	"os"
	"testing"
)

func TestMockReply(t *testing.T) {
	if os.Getenv("MOCKCORD_TEST") == "" {
		t.Skip("start MockCord and set MOCKCORD_TEST=1")
	}
	ctx := context.Background()
	mock := NewMockCord()
	prompt, err := mock.InjectMessage(ctx, "123", "42", "!ping")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := mock.Webhook().Send(ctx, "other"); err != nil {
		t.Fatal(err)
	}
	sent, err := mock.API().SendMessage(ctx, "123", MessagePayload{Content: "pong"})
	if err != nil {
		t.Fatal(err)
	}
	reply, err := mock.WaitForReply(ctx, prompt)
	if err != nil || reply.ID != sent.ID {
		t.Fatal(err, reply)
	}
}

func TestMockRoom(t *testing.T) {
	if os.Getenv("MOCKCORD_TEST") == "" {
		t.Skip("start MockCord and set MOCKCORD_TEST=1")
	}
	ctx := context.Background()
	mock := NewMockCord()
	channel, err := mock.CreateChannel(ctx, "launch")
	if err != nil {
		t.Fatal(err)
	}
	bot, err := mock.CreateBot(ctx, "Pilot")
	if err != nil {
		t.Fatal(err)
	}
	msg, err := bot.API().SendMessage(ctx, channel, MessagePayload{Content: "Ready"})
	if err != nil || msg.Author.Username != "Pilot" || msg.Author.ID == "1" {
		t.Fatal(msg, err)
	}
	if err := mock.API().DeleteChannel(ctx, channel); err != nil {
		t.Fatal(err)
	}
}
