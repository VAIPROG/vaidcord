package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"time"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
)

func main() {
	token := os.Getenv("DISCORD_BOT_TOKEN")
	if token == "" {
		log.Fatal("Set DISCORD_BOT_TOKEN first")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	client := vaidcord.NewClient(vaidcord.Config{Token: token}, nil)
	user, err := client.GetCurrentUser(ctx)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(vaidcord.Bold(user.Username), user.ID)
}
