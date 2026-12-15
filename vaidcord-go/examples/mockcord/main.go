package main

import (
	"context"
	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"log"
)

func main() {
	ctx := context.Background()
	mock := vaidcord.NewMockCord()
	guest, err := mock.InjectMessage(ctx, "124", "42", "!join")
	if err != nil {
		log.Fatal(err)
	}
	step := "Signup:name"
	if _, err := mock.ReportState(ctx, guest, vaidcord.FSMScopeMember, nil, &step); err != nil {
		log.Fatal(err)
	}
	states, err := mock.States(ctx)
	if err != nil {
		log.Fatal(err)
	}
	log.Printf("%d observed conversations", len(states))
	if err := mock.API().DeleteMessage(ctx, "124", guest.ID); err != nil {
		log.Fatal(err)
	}
	message, err := mock.API().SendMessage(ctx, "123", vaidcord.MessagePayload{Content: "**Go** online"})
	if err != nil {
		log.Fatal(err)
	}
	log.Print(message.Content)
}
