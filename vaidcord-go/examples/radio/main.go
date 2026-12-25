package main

import (
	"context"
	"flag"
	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"io"
	"log"
	"os"
	"os/signal"
	"strings"
)

func main() {
	live := flag.Bool("live", false, "Connect to Discord")
	pcm := flag.Bool("pcm", false, "Read stereo s16le at 48 kHz from stdin")
	listen := flag.Bool("listen", false, "Pipe one speaker to stdout as s16le")
	flag.Parse()
	r := vaidcord.Radio{Log: os.Stdout}
	if *live {
		r.Token = os.Getenv("DISCORD_BOT_TOKEN")
		r.Targets = map[string]string{}
		for _, pair := range strings.Split(os.Getenv("VAIDCORD_VOICE_TARGETS"), ",") {
			g, c, ok := strings.Cut(pair, ":")
			if !ok || r.Targets[g] != "" {
				log.Fatal("Use one guild:channel per guild")
			}
			r.Targets[g] = c
		}
	}
	var input io.Reader
	if *pcm {
		input = os.Stdin
	}
	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt)
	defer cancel()
	if *listen {
		info, err := os.Stdout.Stat()
		if err != nil || info.Mode()&os.ModeCharDevice != 0 || *pcm {
			log.Fatal("pipe --listen to a PCM consumer without --pcm")
		}
		id := "1"
		if *live {
			id = os.Getenv("VAIDCORD_LISTEN_USER_ID")
		}
		r.Log = os.Stderr
		if err := r.Listen(ctx, id, os.Stdout); err != nil {
			log.Fatal(err)
		}
		return
	}
	if err := r.Play(ctx, input); err != nil {
		log.Fatal(err)
	}
}
