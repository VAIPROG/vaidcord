package vaidcord

import (
	"context"
	"errors"
	"io"
	"os"
	"os/exec"
	"strings"
)

// Radio plays the same audio across distinct guilds via one native Gateway.
// An empty token and no targets select offline codec verification.
type Radio struct {
	Binary  string
	Token   string
	Targets map[string]string // guild ID -> voice channel ID
	Log     io.Writer
}

// Play streams signed 16-bit little-endian PCM, 48 kHz stereo. Nil plays two notes.
// Pass a cancellable reader for live sources. The worker never enables input.
func (r Radio) Play(ctx context.Context, pcm io.Reader) error {
	bin := r.Binary
	if bin == "" {
		bin = "vaidcord-radio"
	}
	if (r.Token == "") != (len(r.Targets) == 0) {
		return errors.New("radio needs both a bot token and voice targets")
	}
	var rooms, args []string
	for guild, channel := range r.Targets {
		if !validID(guild) || !validID(channel) {
			return errors.New("invalid voice target")
		}
		rooms = append(rooms, guild+":"+channel)
	}
	if len(rooms) > 0 {
		args = append(args, "--live")
	}
	if pcm != nil {
		args = append(args, "--pcm")
	}
	cmd := exec.CommandContext(ctx, bin, args...)
	cmd.Stdin = pcm
	cmd.Stdout = r.Log
	cmd.Stderr = r.Log
	cmd.Env = append(os.Environ(), "DISCORD_BOT_TOKEN="+r.Token, "VAIDCORD_VOICE_TARGETS="+strings.Join(rooms, ","))
	return cmd.Run()
}
