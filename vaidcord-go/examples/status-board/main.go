package main

import (
	"context"
	"log"
	"time"

	vc "github.com/VAIPROG/vaidcord/vaidcord-go"
)

func check(err error) {
	if err != nil {
		log.Fatal(err)
	}
}

func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	mock := vc.NewMockCord()
	chat := mock.API().Chat("123")
	check(chat.Typing(ctx))
	post, err := chat.Say(ctx, "Checking voice…")
	check(err)
	check(chat.Pin(ctx, post.ID))
	_, err = chat.Edit(ctx, post.ID, "Ready")
	check(err)
	current, err := chat.Get(ctx, post.ID)
	check(err)
	if current.Content != "Ready" {
		log.Fatal("Edit failed")
	}
	check(chat.React(ctx, post.ID, "🎧"))
	check(chat.SuperReact(ctx, post.ID, "🎧"))
	check(mock.SuperReact(ctx, "123", post.ID, "42", "dance:123456789012345678", true))
	voters, err := mock.API().ListReactions(ctx, "123", post.ID, "dance:123456789012345678", vc.ReactionQuery{SuperOnly: true})
	check(err)
	if len(voters) != 1 || voters[0].ID != "42" {
		log.Fatal("Missing super reaction")
	}
	check(mock.SuperReact(ctx, "123", post.ID, "42", "dance:123456789012345678", false))
	answer, err := chat.Reply(ctx, post.ID, "Room open")
	check(err)
	check(chat.Unreact(ctx, post.ID, "🎧"))
	check(chat.Unpin(ctx, post.ID))
	check(chat.Delete(ctx, answer.ID))
	check(chat.Delete(ctx, post.ID))
}
