package main

import (
	"context"
	"log"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"github.com/VAIPROG/vaidcord/vaidcord-go/examples/owner-only-command/routers/admin"
)

func main() {
	dispatcher := vaidcord.NewDispatcher()
	dispatcher.Include(admin.Router(admin.Deps{OwnerID: "42"}))

	// Only the second guest should reach the handler.
	for _, id := range []string{"43", "42"} {
		if err := dispatcher.Dispatch(context.Background(), vaidcord.Event{
			Type:    vaidcord.EventMessageCreate,
			Message: &vaidcord.Message{Content: "!admin", Author: vaidcord.User{ID: id}},
		}); err != nil {
			log.Fatal(err)
		}
	}
}
