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
	Logger  *Logger // Optional structured events, separate from worker output.
}

// Play streams signed 16-bit little-endian PCM, 48 kHz stereo. Nil plays two notes.
// Pass a cancellable reader for live sources. The worker never enables input.
func (r Radio) Play(ctx context.Context, pcm io.Reader) error {
	return r.stream(ctx, pcm, "", nil)
}

// Listen writes five seconds of one consenting speaker's audio as stereo
// s16le at 48 kHz. Offline mode sends the test chime to the same writer.
func (r Radio) Listen(ctx context.Context, userID string, dst io.Writer) error {
	if !validID(userID) || dst == nil || len(r.Targets) > 1 {
		return errors.New("listen needs one speaker, a writer and at most one room")
	}
	return r.stream(ctx, nil, userID, dst)
}

func (r Radio) stream(ctx context.Context, pcm io.Reader, userID string, dst io.Writer) error {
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
	if dst != nil {
		args = append(args, "--listen")
	}
	cmd := exec.CommandContext(ctx, bin, args...)
	cmd.Stdin = pcm
	cmd.Stdout = r.Log
	if dst != nil {
		cmd.Stdout = dst
	}
	cmd.Stderr = r.Log
	cmd.Env = append(os.Environ(), "VAIDCORD_LISTEN_USER_ID="+userID, "DISCORD_BOT_TOKEN="+r.Token, "VAIDCORD_VOICE_TARGETS="+strings.Join(rooms, ","))
	logger := r.Logger.withLibrary("vaidcord.radio")
	logger.Debug("Starting voice worker")
	err := cmd.Run()
	if err != nil {
		logger.Failed("Voice worker failed")
	} else {
		logger.Success("Voice worker finished")
	}
	return err
}
