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
}
