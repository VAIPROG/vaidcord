package main

import (
	"context"
	"fmt"
	"log"
	"time"

	vc "github.com/VAIPROG/vaidcord/vaidcord-go"
)

func main() {
	client := vc.NewClient(vc.Config{Token: "local", BaseURL: "http://127.0.0.1:18080/api"}, nil)
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	stage, err := client.GetStageInstanceTyped(ctx, "42")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(stage.ChannelID, stage.Topic)
}
