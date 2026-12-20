package vaidcord

import (
	"bytes"
	"context"
	"errors"
	"mime/multipart"
	"strings"
)

func (c *Client) uploadResource(ctx context.Context, path, filename string, data []byte, fields map[string]string) (map[string]any, error) {
	var buf bytes.Buffer
	w := multipart.NewWriter(&buf)
	for k, v := range fields {
		if err := w.WriteField(k, v); err != nil {
			return nil, err
		}
	}
	file, err := w.CreateFormFile("file", filename)
	if err != nil {
		return nil, err
	}
	if _, err = file.Write(data); err != nil {
		return nil, err
	}
	if err = w.Close(); err != nil {
		return nil, err
	}
	var out map[string]any
	err = c.DoJSON(ctx, "POST", path, wireBody{data: buf.Bytes(), contentType: w.FormDataContentType()}, &out)
	return out, err
}

func (c *Client) UploadApplicationAttachment(ctx context.Context, applicationID string, filename string, data []byte) (map[string]any, error) {
	if !validID(applicationID) {
		return nil, errors.New("invalid Discord ID")
	}
	return c.uploadResource(ctx, "/applications/"+applicationID+"/attachment", filename, data, nil)
}

func (c *Client) EditApplicationCommandPermissions(ctx context.Context, applicationID string, guildID string, commandID string, token string, payload map[string]any) (map[string]any, error) {
	if !validID(applicationID) || !validID(guildID) || !validID(commandID) {
		return nil, errors.New("invalid Discord ID")
	}
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var out map[string]any
	err := c.requestData(ctx, "PUT", "/applications/"+applicationID+"/guilds/"+guildID+"/commands/"+commandID+"/permissions", payload, &out, token)
	return out, err
}

func (c *Client) UpdateApplicationRoleConnectionMetadata(ctx context.Context, applicationID string, payload []map[string]any) ([]map[string]any, error) {
	if !validID(applicationID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out []map[string]any
	err := c.requestData(ctx, "PUT", "/applications/"+applicationID+"/role-connections/metadata", payload, &out, "")
	return out, err
}

func (c *Client) GroupDMAddRecipient(ctx context.Context, channelID string, userID string, payload map[string]any) (map[string]any, error) {
	if !validID(channelID) || !validID(userID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out map[string]any
	err := c.requestData(ctx, "PUT", "/channels/"+channelID+"/recipients/"+userID, payload, &out, "")
	return out, err
}

func (c *Client) ModifyGuildChannelPositions(ctx context.Context, guildID string, payload []map[string]any) error {
	if !validID(guildID) {
		return errors.New("invalid Discord ID")
	}
	return c.requestData(ctx, "PATCH", "/guilds/"+guildID+"/channels", payload, nil, "")
}

func (c *Client) AddGuildMember(ctx context.Context, guildID string, userID string, payload map[string]any) (map[string]any, error) {
	if !validID(guildID) || !validID(userID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out map[string]any
	err := c.requestData(ctx, "PUT", "/guilds/"+guildID+"/members/"+userID, payload, &out, "")
	return out, err
}

func (c *Client) GetGuildNewMemberWelcome(ctx context.Context, guildID string) (map[string]any, error) {
	if !validID(guildID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out map[string]any
	err := c.requestData(ctx, "GET", "/guilds/"+guildID+"/new-member-welcome", nil, &out, "")
	return out, err
}

func (c *Client) ModifyGuildRolePositions(ctx context.Context, guildID string, payload []map[string]any) ([]map[string]any, error) {
	if !validID(guildID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out []map[string]any
	err := c.requestData(ctx, "PATCH", "/guilds/"+guildID+"/roles", payload, &out, "")
	return out, err
}

func (c *Client) CreateGuildSticker(ctx context.Context, guildID string, name, description, tags string, filename string, data []byte) (map[string]any, error) {
	if !validID(guildID) {
		return nil, errors.New("invalid Discord ID")
	}
	return c.uploadResource(ctx, "/guilds/"+guildID+"/stickers", filename, data, map[string]string{"name": name, "description": description, "tags": tags})
}

func (c *Client) BulkUpdateLobbyMembers(ctx context.Context, lobbyID string, payload []map[string]any) ([]map[string]any, error) {
	if !validID(lobbyID) {
		return nil, errors.New("invalid Discord ID")
	}
	var out []map[string]any
	err := c.requestData(ctx, "POST", "/lobbies/"+lobbyID+"/members/bulk", payload, &out, "")
	return out, err
}

func (c *Client) UpdateUserMessageExternalModerationMetadata(ctx context.Context, userID1 string, userID2 string, messageID string, payload map[string]any) error {
	if !validID(userID1) || !validID(userID2) || !validID(messageID) {
		return errors.New("invalid Discord ID")
	}
	return c.requestData(ctx, "PUT", "/partner-sdk/dms/"+userID1+"/"+userID2+"/messages/"+messageID+"/moderation-metadata", payload, nil, "")
}

func (c *Client) PartnerSDKUnmergeProvisionalAccount(ctx context.Context, payload map[string]any) error {
	return c.requestData(ctx, "POST", "/partner-sdk/provisional-accounts/unmerge", payload, nil, "")
}

func (c *Client) BotPartnerSDKUnmergeProvisionalAccount(ctx context.Context, payload map[string]any) error {
	return c.requestData(ctx, "POST", "/partner-sdk/provisional-accounts/unmerge/bot", payload, nil, "")
}

func (c *Client) PartnerSDKToken(ctx context.Context, payload map[string]any) (map[string]any, error) {
	var out map[string]any
	err := c.requestData(ctx, "POST", "/partner-sdk/token", payload, &out, "")
	return out, err
}

func (c *Client) BotPartnerSDKToken(ctx context.Context, payload map[string]any) (map[string]any, error) {
	var out map[string]any
	err := c.requestData(ctx, "POST", "/partner-sdk/token/bot", payload, &out, "")
	return out, err
}

func (c *Client) DeleteCurrentUserApplicationRoleConnection(ctx context.Context, applicationID string, token string) error {
	if !validID(applicationID) {
		return errors.New("invalid Discord ID")
	}
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return errors.New("expected an OAuth2 access token")
	}
	return c.requestData(ctx, "DELETE", "/users/@me/applications/"+applicationID+"/role-connection", nil, nil, token)
}

func (c *Client) GetCurrentUserApplicationRoleConnection(ctx context.Context, applicationID string, token string) (map[string]any, error) {
	if !validID(applicationID) {
		return nil, errors.New("invalid Discord ID")
	}
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var out map[string]any
	err := c.requestData(ctx, "GET", "/users/@me/applications/"+applicationID+"/role-connection", nil, &out, token)
	return out, err
}

func (c *Client) UpdateCurrentUserApplicationRoleConnection(ctx context.Context, applicationID string, token string, payload map[string]any) (map[string]any, error) {
	if !validID(applicationID) {
		return nil, errors.New("invalid Discord ID")
	}
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var out map[string]any
	err := c.requestData(ctx, "PUT", "/users/@me/applications/"+applicationID+"/role-connection", payload, &out, token)
	return out, err
}

func (c *Client) GetCurrentUserConnections(ctx context.Context, token string) ([]map[string]any, error) {
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var out []map[string]any
	err := c.requestData(ctx, "GET", "/users/@me/connections", nil, &out, token)
	return out, err
}

func (c *Client) GetCurrentUserGuildMember(ctx context.Context, guildID string, token string) (map[string]any, error) {
	if !validID(guildID) {
		return nil, errors.New("invalid Discord ID")
	}
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var out map[string]any
	err := c.requestData(ctx, "GET", "/users/@me/guilds/"+guildID+"/member", nil, &out, token)
	return out, err
}
