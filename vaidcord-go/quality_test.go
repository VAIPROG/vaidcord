package vaidcord

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"sync/atomic"
	"testing"
)

func TestRESTSafety(t *testing.T) {
	raw, err := os.ReadFile("../vaidcord-rust/tests/fixtures/rest-redirects.json")
	if err != nil {
		t.Fatal(err)
	}
	var statuses []int
	if err = json.Unmarshal(raw, &statuses); err != nil {
		t.Fatal(err)
	}
	config := Config{Token: "bot-secret", ProxyURL: "http://name:proxy-secret@localhost:8080"}
	for _, v := range []any{config, NewClient(config, nil)} {
		if strings.Contains(fmt.Sprintf("%v %+v %#v", v, v, v), "secret") {
			t.Fatal("credentials in debug output")
		}
	}
	for _, status := range statuses {
		t.Run(fmt.Sprint(status), func(t *testing.T) {
			var count atomic.Int32
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if count.Add(1) == 1 {
					w.Header().Set("Location", "/unexpected")
					w.WriteHeader(status)
				}
			}))
			defer server.Close()
			custom := server.Client()
			client := NewClient(Config{Token: "fixture", BaseURL: server.URL}, custom)
			err := client.DoJSON(context.Background(), "POST", "/channels/1/messages", map[string]string{"content": "fixture"}, nil)
			var api *APIError
			if !errors.As(err, &api) || api.StatusCode != status || count.Load() != 1 || custom.CheckRedirect != nil {
				t.Fatalf("unexpected redirect behavior: %v, requests %d", err, count.Load())
			}
		})
	}
}

func FuzzSnowflake(f *testing.F) {
	for _, id := range []uint64{0, 4194303, 4194304, ^uint64(0)} {
		f.Add(id)
	}
	f.Fuzz(func(t *testing.T, id uint64) {
		if SnowflakeTimeMS(id) != int64(id/4194304)+1420070400000 {
			t.Fatal(id)
		}
	})
}

func BenchmarkSnowflake(b *testing.B) {
	for b.Loop() {
		SnowflakeTimeMS(1499484508611936439)
	}
}

func FuzzRTP(f *testing.F) {
	f.Add(make([]byte, 12))
	f.Add([]byte{0x90, 120})
	f.Fuzz(func(t *testing.T, data []byte) {
		packet, err := ParseRTPPacket(data)
		if err != nil {
			return
		}
		if len(packet.Header) < 12 || len(packet.Header)+len(packet.Payload) != len(data) ||
			!bytes.HasPrefix(data, packet.Header) || !bytes.HasSuffix(data, packet.Payload) {
			t.Fatal("RTP partition lost bytes")
		}
	})
}

func TestSharedVoiceStates(t *testing.T) {
	raw, err := os.ReadFile("../vaidcord-rust/tests/fixtures/voice-states.json")
	if err != nil {
		t.Fatal(err)
	}
	var rows []struct {
		Name     string
		T        string
		D        json.RawMessage
		Expected *struct{ Left, Muted, Deafened bool }
	}
	if err = json.Unmarshal(raw, &rows); err != nil {
		t.Fatal(err)
	}
	for _, row := range rows {
		t.Run(row.Name, func(t *testing.T) {
			event, ok := ParseDispatch(GatewayDispatch{Type: row.T, Data: row.D})
			if !ok || !bytes.Equal(event.Raw, row.D) {
				t.Fatal("lost raw dispatch")
			}
			state := event.VoiceState
			want := row.Expected
			if want == nil {
				if state != nil {
					t.Fatal("invalid state accepted")
				}
				return
			}
			if state == nil || state.Left() != want.Left || state.IsMuted() != want.Muted || state.IsDeafened() != want.Deafened {
				t.Fatal("unexpected flags")
			}
			var data map[string]any
			if err := json.Unmarshal(row.D, &data); err != nil {
				t.Fatal(err)
			}
			if state.ChannelID != nil && *state.ChannelID != data["channel_id"] {
				t.Fatal("channel ID changed")
			}
		})
	}
}
