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
