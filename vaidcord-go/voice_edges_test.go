//go:build voice

package vaidcord

import (
	"io"
	"testing"
)

func TestVoiceSourceBoundaries(t *testing.T) {
	frames := make(chan []byte, 1)
	frames <- OpusSilenceFrame
	close(frames)
	for _, s := range []AudioSource{NewOpusPacketSource(OpusSilenceFrame), NewOpusChannelSource(frames), NewSilenceSource(20)} {
		if data, err := s.ReadOpus(); err != nil || len(data) == 0 {
			t.Fatal(data, err)
		}
		if _, err := s.ReadOpus(); err != io.EOF {
			t.Fatal(err)
		}
		if err := s.Close(); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := NewSilenceSource(-20).ReadOpus(); err != io.EOF {
		t.Fatal(err)
	}
	c := NewVoiceConnection(VoiceServerInfo{}, VoiceGatewayConfig{})
	if c.Ready() != nil || c.SessionDescription() != nil || c.Box() != nil || c.Err() != nil || c.Latency() != 0 {
		t.Fatal("unexpected initial state")
	}
	if _, err := c.SealOpusFrame(OpusSilenceFrame); err == nil {
		t.Fatal("not connected")
	}
	if c.SendOpusFrame(OpusSilenceFrame) == nil || c.Speaking(1) == nil {
		t.Fatal("not connected")
	}
	if c.Listen(t.Context(), nil) == nil {
		t.Fatal("nil sink")
	}
}
