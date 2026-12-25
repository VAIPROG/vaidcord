// Replace !ping with !other to see the prefix filter reject a message.
package main

import (
	"context"
	"fmt"
	"log"

	"github.com/VAIPROG/vaidcord/vaidcord-go"
)

func main() {
	router := vaidcord.NewRouter()

	router.OnMessage(func(_ context.Context, message vaidcord.Message) error {
		fmt.Println(vaidcord.InlineCode(message.Content))
		return nil
	}, vaidcord.ContentStartsWith("!ping"))

	if err := router.DispatchMessage(context.Background(), vaidcord.Message{
		Content: "!ping",
		Author:  vaidcord.User{ID: "42", Username: "tester"},
	}); err != nil {
		log.Fatal(err)
	}
}
