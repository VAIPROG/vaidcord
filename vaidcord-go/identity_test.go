package vaidcord

import (
	"bytes"
	"context"
	"os"
	"testing"
)

func TestMockIdentity(t *testing.T) {
	if os.Getenv("MOCKCORD_TEST") == "" {
		t.Skip("start MockCord and set MOCKCORD_TEST=1")
	}
	api := NewMockCord().API()
	ctx := context.Background()
	if v, err := api.GetCurrentAuthorization(ctx, "mock-user"); err != nil || v["scopes"] == nil {
		t.Fatal(err, v)
	}
	if v, err := api.GetUserInfo(ctx, "mock-user"); err != nil || v["sub"] != "2" {
		t.Fatal(err, v)
	}
	if _, err := api.GetUserInfo(ctx, "bad"); err == nil {
		t.Fatal("invalid bearer accepted")
	}
	if v, err := api.GetBotApplicationInfo(ctx); err != nil || v["id"] != "1" {
		t.Fatal(err, v)
	}
	if v, err := api.GetPublicKeys(ctx); err != nil || v["keys"] == nil {
		t.Fatal(err, v)
	}
	if png, err := api.GetGuildWidgetPNG(ctx, "999", "banner2"); err != nil || !bytes.HasPrefix(png, []byte("\x89PNG\r\n\x1a\n")) {
		t.Fatal(err)
	}
	if _, err := api.GetGuildWidgetPNG(ctx, "1", "shield"); err == nil {
		t.Fatal("missing guild")
	}
}
