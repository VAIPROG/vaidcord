package vaidcord

import (
	"context"
	"testing"
)

func TestConversationGuard(t *testing.T) {
	ctx := context.Background()
	r := NewRouter()
	calls, hits := 0, 0
	r.Use(func(ctx context.Context, e Event, next Handler) error { calls++; return next(ctx, e) }, MessageGuard{Channels: []string{"1"}, Prefix: "!"}.Middleware())
	r.Message().Handle(func(context.Context, Message) error { hits++; return nil })
	for _, m := range []Message{{ChannelID: "1", Content: "!"}, {ChannelID: "2", Content: "!"}, {ChannelID: "1", Content: "!", Author: User{Bot: true}}, {ChannelID: "1"}} {
		if err := r.DispatchMessage(ctx, m); err != nil {
			t.Fatal(err)
		}
	}
	if calls != 4 || hits != 1 {
		t.Fatal(calls, hits)
	}
}
func TestForm(t *testing.T) {
	ctx := context.Background()
	c := NewFSMManager(nil).User("7")
	f, err := c.Form("Join", "name", "city")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.Capture(ctx, "bad"); err == nil {
		t.Fatal("inactive")
	}
	if s, e := f.Advance(ctx); e != nil || s != "Join:name" {
		t.Fatal(s, e)
	}
	if s, e := f.Capture(ctx, "Ada"); e != nil || s != "Join:city" {
		t.Fatal(s, e)
	}
	if s, e := f.Rewind(ctx); e != nil || s != "Join:name" {
		t.Fatal(s, e)
	}
	if _, e := f.Capture(ctx, "Luna"); e != nil {
		t.Fatal(e)
	}
	if s, e := f.Capture(ctx, "Paris"); e != nil || s != "" {
		t.Fatal(s, e)
	}
	data, e := f.Finish(ctx)
	if e != nil || data["name"] != "Luna" || data["city"] != "Paris" {
		t.Fatal(data, e)
	}
	if s, e := c.GetState(ctx); e != nil || s != "" {
		t.Fatal(s, e)
	}
}
