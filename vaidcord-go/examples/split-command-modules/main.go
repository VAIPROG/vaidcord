package main

import (
	"context"
	"log"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"github.com/VAIPROG/vaidcord/vaidcord-go/examples/split-command-modules/routers/hello"
)

func main() {
	dispatcher := vaidcord.NewDispatcher()
	dispatcher.Include(hello.Router())

	if err := dispatcher.Dispatch(context.Background(), vaidcord.Event{
		Type:    vaidcord.EventMessageCreate,
		Message: &vaidcord.Message{Content: "!start", Author: vaidcord.User{Username: "tester"}},
	}); err != nil {
		log.Fatal(err)
	}
}
