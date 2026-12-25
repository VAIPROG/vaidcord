package main

import (
	"context"
	"fmt"
	"log"
	"time"

	vc "github.com/VAIPROG/vaidcord/vaidcord-go"
)

func main() {
	client := vc.NewMockCord().API()
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	stage, err := client.GetStageInstanceTyped(ctx, "42")
	if err != nil {
		log.Fatal(err)
	}
	if stage.ChannelID != "42" {
		log.Fatal("unexpected stage channel")
	}
	fmt.Println(stage.GuildID, "•", stage.Topic, "• privacy", stage.PrivacyLevel)
}
