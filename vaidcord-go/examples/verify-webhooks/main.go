// Run the four clients through mockcord/tests/webhooks.py with port 18081 free.
// Run with mockcord/tests/webhooks.py.
package main

import (
	"context"
	"github.com/VAIPROG/vaidcord/vaidcord-go"
	"log"
)

func check(err error) {
	if err != nil {
		log.Fatal(err)
	}
}
func must[T any](v T, err error) T { check(err); return v }
func main() {
	ctx := context.Background()
	api := vaidcord.NewMockCord().API()
	must(api.FetchWebhook(ctx, "7"))
	must(api.ModifyWebhook(ctx, "7", map[string]any{"name": "News"}))
	hook := api.Webhook("7", "mock-hook").Thread("8")
	must(hook.Fetch(ctx))
	must(hook.Modify(ctx, map[string]any{"name": "News"}))
	must(hook.Send(ctx, "hello"))
	must(hook.GetMessage(ctx, "42"))
	must(hook.Edit(ctx, "42", "updated"))
	check(hook.DeleteMessage(ctx, "42"))
	check(hook.GitHub(ctx, "push", map[string]any{"ref": "main"}))
	must(hook.Slack(ctx, map[string]any{"text": "hello"}))
	must(hook.Original(ctx))
	must(hook.EditOriginal(ctx, "updated"))
	check(hook.DeleteOriginal(ctx))
	check(hook.Delete(ctx))
	check(api.DeleteWebhookResource(ctx, "7"))
	ids := must(api.GetInviteTargetUsers(ctx, "team"))
	check(api.UpdateInviteTargetUsers(ctx, "team", ids))
}
