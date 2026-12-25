// Start MockCord first. Check the bot username before the temporary channel disappears.
// Start MockCord first. Create a room, send as a bot, then remove the room.
package main

import (
	"context"
	"fmt"
	"log"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
)

func run(ctx context.Context) error {
	mock := vaidcord.NewMockCord()
	pilot, err := mock.CreateBot(ctx, "Pilot")
	if err != nil {
		return err
	}
	room, err := mock.CreateChannel(ctx, "mission-control")
	if err != nil {
		return err
	}
	defer func() {
		if err := mock.API().DeleteChannel(ctx, room); err != nil {
			log.Print(err)
		}
	}()
	msg, err := pilot.API().SendMessage(ctx, room, vaidcord.MessagePayload{Content: "Ready for launch"})
	if err != nil {
		return err
	}
	fmt.Println(msg.Author.Username, msg.Content)
	return nil
}
func main() {
	if err := run(context.Background()); err != nil {
		log.Fatal(err)
	}
}
