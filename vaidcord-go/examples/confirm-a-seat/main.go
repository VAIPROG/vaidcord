// Use a fresh MockCord workspace. Follow the lounge:yes button ID through the callback.
package main

import (
	"context"
	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"log"
)

func main() {
	ctx := context.Background()
	mock := vaidcord.NewMockCord()
	if _, err := mock.SetProfile(ctx, "42", map[string]any{"username": "Luna", "global_name": "Luna", "bio": "Local voice check"}); err != nil {
		log.Fatal(err)
	}
	prompt, err := vaidcord.Confirm("Join the lounge?", "lounge")
	if err != nil {
		log.Fatal(err)
	}
	message, err := mock.API().SendMessage(ctx, "124", prompt)
	if err != nil {
		log.Fatal(err)
	}
	click, err := mock.ClickButton(ctx, "124", message.ID, "lounge:yes", "42")
	if err != nil {
		log.Fatal(err)
	}
	if err := mock.API().CreateInteractionResponse(ctx, click.ID, click.Token, vaidcord.InteractionResponse{
		Type: vaidcord.InteractionResponseChannelMessageWithSource,
		Data: &vaidcord.InteractionResponseData{Content: "Welcome!"},
	}); err != nil {
		log.Fatal(err)
	}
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
	if err := mock.IndexPending(ctx, 1, 0); err != nil {
		log.Fatal(err)
	}
	found := false
	for hit, err := range mock.API().IterSearchHits(ctx, "999", vaidcord.SearchGuildMessagesQuery{
		AuthorID: vaidcord.QueryParam([]string{"42"}), ChannelID: vaidcord.QueryParam([]string{"124"}),
		Content: vaidcord.QueryParam("!join"),
	}) {
		if err != nil {
			log.Fatal(err)
		}
		if hit["id"] == guest.ID {
			found = true
			break
		}
	}
	if !found {
		log.Fatal("missing guest message")
	}
	if err := mock.API().DeleteMessage(ctx, "124", guest.ID); err != nil {
		log.Fatal(err)
	}
	message, err = mock.API().SendMessage(ctx, "123", vaidcord.MessagePayload{Content: "**Go** online"})
	if err != nil {
		log.Fatal(err)
	}
	log.Print(message.Content)
}
