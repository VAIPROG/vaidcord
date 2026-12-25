package vaidcord

import (
	"context"
	"os"
	"testing"
)

func TestExtendedREST(t *testing.T) {
	if os.Getenv("VAIDCORD_RECORDER") != "1" {
		t.Skip("run mockcord/tests/extended.py")
	}
	ctx := context.Background()
	api := NewMockCord().API()
	if out, err := api.UploadApplicationAttachment(ctx, "1", "fixture.bin", []byte("abc")); err != nil || out["id"] != "9" {
		t.Fatal("UploadApplicationAttachment", err)
	}
	if out, err := api.EditApplicationCommandPermissions(ctx, "1", "2", "3", "demo", map[string]any{"permissions": []any{}}); err != nil || out["id"] != "9" {
		t.Fatal("EditApplicationCommandPermissions", err)
	}
	if out, err := api.UpdateApplicationRoleConnectionMetadata(ctx, "1", []map[string]any{{"key": "wins", "type": 1, "name": "Wins", "description": "Games won"}}); err != nil || out == nil || len(out) != 0 {
		t.Fatal("UpdateApplicationRoleConnectionMetadata", err)
	}
	if out, err := api.GroupDMAddRecipient(ctx, "1", "2", map[string]any{"access_token": "guest"}); err != nil || out["id"] != "9" {
		t.Fatal("GroupDMAddRecipient", err)
	}
	if out, err := api.GroupDMAddRecipient(ctx, "1", "2", map[string]any{"access_token": "guest"}); err != nil || out != nil {
		t.Fatal("GroupDMAddRecipient", err)
	}
	if err := api.ModifyGuildChannelPositions(ctx, "1", []map[string]any{{"id": "9", "position": 2}}); err != nil {
		t.Fatal("ModifyGuildChannelPositions", err)
	}
	if out, err := api.AddGuildMember(ctx, "1", "2", map[string]any{"access_token": "guest"}); err != nil || out["id"] != "9" {
		t.Fatal("AddGuildMember", err)
	}
	if out, err := api.AddGuildMember(ctx, "1", "2", map[string]any{"access_token": "guest"}); err != nil || out != nil {
		t.Fatal("AddGuildMember", err)
	}
	if out, err := api.GetGuildNewMemberWelcome(ctx, "1"); err != nil || out["id"] != "9" {
		t.Fatal("GetGuildNewMemberWelcome", err)
	}
	if out, err := api.GetGuildNewMemberWelcome(ctx, "1"); err != nil || out != nil {
		t.Fatal("GetGuildNewMemberWelcome", err)
	}
	if out, err := api.ModifyGuildRolePositions(ctx, "1", []map[string]any{{"id": "9", "position": 2}}); err != nil || out == nil || len(out) != 0 {
		t.Fatal("ModifyGuildRolePositions", err)
	}
	if out, err := api.CreateGuildSticker(ctx, "1", "Star", "Blue", "star", "fixture.bin", []byte("abc")); err != nil || out["id"] != "9" {
		t.Fatal("CreateGuildSticker", err)
	}
	if out, err := api.BulkUpdateLobbyMembers(ctx, "1", []map[string]any{{"id": "9"}}); err != nil || out == nil || len(out) != 0 {
		t.Fatal("BulkUpdateLobbyMembers", err)
	}
	if err := api.UpdateUserMessageExternalModerationMetadata(ctx, "1", "2", "3", map[string]any{"flag": "review"}); err != nil {
		t.Fatal("UpdateUserMessageExternalModerationMetadata", err)
	}
	if err := api.PartnerSDKUnmergeProvisionalAccount(ctx, map[string]any{"client_id": "1", "external_auth_type": 1, "external_auth_token": "demo"}); err != nil {
		t.Fatal("PartnerSDKUnmergeProvisionalAccount", err)
	}
	if err := api.BotPartnerSDKUnmergeProvisionalAccount(ctx, map[string]any{"external_user_id": "guest"}); err != nil {
		t.Fatal("BotPartnerSDKUnmergeProvisionalAccount", err)
	}
	if out, err := api.PartnerSDKToken(ctx, map[string]any{"client_id": "1", "external_auth_type": 1, "external_auth_token": "demo"}); err != nil || out["id"] != "9" {
		t.Fatal("PartnerSDKToken", err)
	}
	if out, err := api.BotPartnerSDKToken(ctx, map[string]any{"external_user_id": "guest"}); err != nil || out["id"] != "9" {
		t.Fatal("BotPartnerSDKToken", err)
	}
	if err := api.DeleteCurrentUserApplicationRoleConnection(ctx, "1", "demo"); err != nil {
		t.Fatal("DeleteCurrentUserApplicationRoleConnection", err)
	}
	if out, err := api.GetCurrentUserApplicationRoleConnection(ctx, "1", "demo"); err != nil || out["id"] != "9" {
		t.Fatal("GetCurrentUserApplicationRoleConnection", err)
	}
	if out, err := api.UpdateCurrentUserApplicationRoleConnection(ctx, "1", "demo", map[string]any{"metadata": map[string]any{"wins": "2"}}); err != nil || out["id"] != "9" {
		t.Fatal("UpdateCurrentUserApplicationRoleConnection", err)
	}
	if out, err := api.GetCurrentUserConnections(ctx, "demo"); err != nil || out == nil || len(out) != 0 {
		t.Fatal("GetCurrentUserConnections", err)
	}
	if out, err := api.GetCurrentUserGuildMember(ctx, "1", "demo"); err != nil || out["id"] != "9" {
		t.Fatal("GetCurrentUserGuildMember", err)
	}

	if err := api.DeleteChannel(ctx, "1"); err != nil {
		t.Fatal("DeleteChannel", err)
	}
	if err := api.DeleteMessage(ctx, "1", "2"); err != nil {
		t.Fatal("DeleteMessage", err)
	}
	if err := api.DeleteAllReactions(ctx, "1", "2"); err != nil {
		t.Fatal("DeleteAllReactions", err)
	}
	if err := api.ClearEmoji(ctx, "1", "2", "wave:77"); err != nil {
		t.Fatal("ClearEmoji", err)
	}
	if err := api.DeleteOwnReaction(ctx, "1", "2", "wave:77"); err != nil {
		t.Fatal("DeleteOwnReaction", err)
	}
	if err := api.DeleteUserReaction(ctx, "1", "2", "wave:77", "4"); err != nil {
		t.Fatal("DeleteUserReaction", err)
	}
	if err := api.LeaveThread(ctx, "1"); err != nil {
		t.Fatal("LeaveThread", err)
	}
	if err := api.RemoveGuildBan(ctx, "1", "2"); err != nil {
		t.Fatal("RemoveGuildBan", err)
	}
	if err := api.RemoveGuildMember(ctx, "1", "2"); err != nil {
		t.Fatal("RemoveGuildMember", err)
	}
	if err := api.RemoveGuildMemberRole(ctx, "1", "2", "3"); err != nil {
		t.Fatal("RemoveGuildMemberRole", err)
	}
	if err := api.DeleteGuildRole(ctx, "1", "2"); err != nil {
		t.Fatal("DeleteGuildRole", err)
	}
	if _, err := api.ListGlobalCommands(ctx, "1"); err != nil {
		t.Fatal("ListGlobalCommands", err)
	}
	if _, err := api.ListGuildCommands(ctx, "1", "2"); err != nil {
		t.Fatal("ListGuildCommands", err)
	}
	if _, err := api.FetchChannel(ctx, "1"); err != nil {
		t.Fatal("FetchChannel", err)
	}
	if _, err := api.GetChannelMessages(ctx, "1", 10); err != nil {
		t.Fatal("GetChannelMessages", err)
	}
	if _, err := api.GetMessage(ctx, "1", "2"); err != nil {
		t.Fatal("GetMessage", err)
	}
	if _, err := api.ListReactions(ctx, "1", "2", "wave:77", ReactionQuery{}); err != nil {
		t.Fatal("ListReactions", err)
	}
	if _, err := api.FetchGuild(ctx, "1"); err != nil {
		t.Fatal("FetchGuild", err)
	}
	if _, err := api.GetGuildChannels(ctx, "1"); err != nil {
		t.Fatal("GetGuildChannels", err)
	}
	if _, err := api.ListGuildMembers(ctx, "1", 10, ""); err != nil {
		t.Fatal("ListGuildMembers", err)
	}
	if _, err := api.GetGuildMember(ctx, "1", "2"); err != nil {
		t.Fatal("GetGuildMember", err)
	}
	if _, err := api.GetGuildRoles(ctx, "1"); err != nil {
		t.Fatal("GetGuildRoles", err)
	}
	if _, err := api.GetGuildWidgetPNG(ctx, "1", "shield"); err != nil {
		t.Fatal("GetGuildWidgetPNG", err)
	}
	if _, err := api.GetCurrentAuthorization(ctx, "demo"); err != nil {
		t.Fatal("GetCurrentAuthorization", err)
	}
	if _, err := api.GetBotApplicationInfo(ctx); err != nil {
		t.Fatal("GetBotApplicationInfo", err)
	}
	if _, err := api.GetUserInfo(ctx, "demo"); err != nil {
		t.Fatal("GetUserInfo", err)
	}
	if _, err := api.GetCurrentUser(ctx); err != nil {
		t.Fatal("GetCurrentUser", err)
	}
	if _, err := api.ModifyChannel(ctx, "1", map[string]any{"name": "test"}); err != nil {
		t.Fatal("ModifyChannel", err)
	}
	if _, err := api.EditMessage(ctx, "1", "2", MessagePayload{Content: "hello"}); err != nil {
		t.Fatal("EditMessage", err)
	}
	if _, err := api.ModifyGuildRole(ctx, "1", "2", map[string]any{"name": "test"}); err != nil {
		t.Fatal("ModifyGuildRole", err)
	}
	if _, err := api.SendMessage(ctx, "1", MessagePayload{Content: "hello"}); err != nil {
		t.Fatal("SendMessage", err)
	}
	if _, err := api.StartThreadWithMessage(ctx, "1", "2", ThreadPayload{Name: "test"}); err != nil {
		t.Fatal("StartThreadWithMessage", err)
	}
	if _, err := api.StartThreadWithoutMessage(ctx, "1", ThreadPayload{Name: "test", Type: 11}); err != nil {
		t.Fatal("StartThreadWithoutMessage", err)
	}
	if _, err := api.CreateGuildRole(ctx, "1", map[string]any{"name": "test"}); err != nil {
		t.Fatal("CreateGuildRole", err)
	}
	if err := api.CreateInteractionResponse(ctx, "1", "sample", InteractionResponse{Type: 4, Data: &InteractionResponseData{Content: "hello"}}); err != nil {
		t.Fatal("CreateInteractionResponse", err)
	}
	if _, err := api.BulkOverwriteGlobalCommands(ctx, "1", []map[string]any{}); err != nil {
		t.Fatal("BulkOverwriteGlobalCommands", err)
	}
	if _, err := api.BulkOverwriteGuildCommands(ctx, "1", "2", []map[string]any{}); err != nil {
		t.Fatal("BulkOverwriteGuildCommands", err)
	}
	if err := api.CreateReaction(ctx, "1", "2", "wave:77"); err != nil {
		t.Fatal("CreateReaction", err)
	}
	if err := api.JoinThread(ctx, "1"); err != nil {
		t.Fatal("JoinThread", err)
	}
	if err := api.CreateGuildBan(ctx, "1", "2", map[string]any{"delete_message_seconds": 5}); err != nil {
		t.Fatal("CreateGuildBan", err)
	}
	if err := api.AddGuildMemberRole(ctx, "1", "2", "3"); err != nil {
		t.Fatal("AddGuildMemberRole", err)
	}
	if _, err := api.CreateForum(ctx, "1", "demos", []string{"Rust"}, true); err != nil {
		t.Fatal(err)
	}
	if _, err := api.ForumPost(ctx, "1", "Echo", "@everyone", "42"); err != nil {
		t.Fatal(err)
	}
}
