// Run from vaidcord-go with MockCord listening on port 18081.
package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log"
	"os"
	"time"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
)

func run(ctx context.Context) error {
	data, err := os.ReadFile("../tools/mod-desk.json")
	if err != nil {
		return err
	}
	var cases [][3]string
	if err = json.Unmarshal(data, &cases); err != nil {
		return err
	}
	mock := vaidcord.NewMockCord()
	room, err := mock.CreateChannel(ctx, "mod-desk")
	if err != nil {
		return err
	}
	defer func() {
		if err := mock.API().DeleteChannel(context.Background(), room); err != nil {
			log.Print(err)
		}
	}()
	d := desk{open: make(map[string]string)}
	for _, step := range cases {
		user, command, expected := step[0], step[1], step[2]
		msg, err := mock.InjectMessage(ctx, room, user, command)
		if err != nil {
			return err
		}
		reply := d.reply(msg.Author.ID, msg.Content)
		sent, err := mock.API().SendMessage(ctx, room, vaidcord.MessagePayload{Content: reply})
		if err != nil {
			return err
		}
		fmt.Println(user, command, "→", sent.Content)
		if sent.Content != expected {
			return fmt.Errorf("expected %s", expected)
		}
	}
	return nil
}
func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	if err := run(ctx); err != nil {
		log.Fatal(err)
	}
}
