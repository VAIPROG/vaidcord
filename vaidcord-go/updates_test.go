package vaidcord

import (
	"context"
	"fmt"
	"strings"
	"testing"
)

func TestGatewayUpdates(t *testing.T) {
	parse := func(kind EventType, body string) Event {
		t.Helper()
		ev, ok := ParseDispatch(GatewayDispatch{Type: string(kind), Data: []byte(body)})
		if !ok || string(ev.Raw) != body {
			t.Fatal(kind)
		}
		return ev
	}
	r := NewRouter()
	hits := 0
	r.OnSuperReaction("💜").Handle(func(_ context.Context, e Event) error { hits++; return nil })
	d := NewDispatcher()
	d.Include(r)
	for _, body := range []string{`{"emoji":{"name":"💜"}}`, `{"type":1,"emoji":{"name":"💜"}}`, `{"burst":true,"emoji":{"name":"💜","id":"42"}}`, `{"type":"bad"}`} {
		if err := d.Dispatch(t.Context(), parse(EventReactionAdd, body)); err != nil {
			t.Fatal(err)
		}
	}
	if hits != 1 {
		t.Fatal(hits)
	}
	if !ReactionEmoji("42")(parse(EventReactionRemove, `{"emoji":{"id":"42","name":null}}`)) {
		t.Fatal("custom emoji")
	}
	if parse(EventReactionRemoveAll, `{"message_id":"1"}`).ReactionClear.MessageID != "1" {
		t.Fatal("clear")
	}
	if !parse(EventVoiceStateUpdate, `{"channel_id":null}`).VoiceState.Left() {
		t.Fatal("leave")
	}
	if parse(EventPollVoteAdd, `{"answer_id":4}`).PollVote.AnswerID != 4 {
		t.Fatal("poll")
	}
	if parse(EventTypingStart, `{"timestamp":123}`).Typing.Timestamp != 123 {
		t.Fatal("typing")
	}
	if len(parse(EventMessageDeleteBulk, `{"ids":["1","2"]}`).BulkDeleted.IDs) != 2 {
		t.Fatal("bulk")
	}
	v := parse(EventVoiceServerUpdate, `{"endpoint":null,"token":"sensitive"}`).VoiceServer
	if strings.Contains(fmt.Sprintf("%v %#v", v, v), "sensitive") {
		t.Fatal("voice token exposed")
	}
	for _, body := range []string{`{"sound_id":"42"}`, `{"sound_id":42}`} {
		if parse(EventVoiceChannelEffect, body).VoiceEffect.SoundID.String() != "42" {
			t.Fatal("sound")
		}
	}
}
