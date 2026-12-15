package main

import (
	"context"
	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"log"
)

func main() {
	config, err := vaidcord.ConfigForMode("MOCK", "")
	if err != nil {
		log.Fatal(err)
	}
	message, err := vaidcord.NewClient(config, nil).SendMessage(context.Background(), "123", vaidcord.MessagePayload{Content: "**Go** online"})
	if err != nil {
		log.Fatal(err)
	}
	log.Print(message.Content)
}
