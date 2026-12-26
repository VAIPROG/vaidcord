package vaidcord

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"
)

// Client is the Discord REST client. It enforces per-route rate-limit
// buckets (X-RateLimit-* headers), sleeps and retries on 429, and retries
// with exponential backoff on 5xx/network failures. All methods accept a
// context and honour its cancellation.
type Client struct {
	metrics    *RestMetrics
	config     Config
	http       *http.Client
	limiter    *rateLimiter
	proxyError error
}

func validProxy(endpoint *url.URL) bool {
	if endpoint.Hostname() == "" || endpoint.RawQuery != "" || endpoint.Fragment != "" ||
		(endpoint.Path != "" && endpoint.Path != "/") {
		return false
	}
	if endpoint.Port() != "" {
		port, err := strconv.ParseUint(endpoint.Port(), 10, 16)
		if err != nil || port == 0 {
			return false
		}
	}
	switch endpoint.Scheme {
	case "http", "https":
		return true
	case "socks4", "socks4a":
		return endpoint.Port() != "" && endpoint.User == nil
	case "socks5", "socks5h":
		return endpoint.Port() != ""
	default:
		return false
	}
}

func NewClient(config Config, httpClient *http.Client) *Client {
	config = config.WithDefaults()
	if httpClient == nil {
		httpClient = http.DefaultClient
		if config.ProxyURL != "" {
			proxyURL, err := url.Parse(config.ProxyURL)
			if err != nil || !validProxy(proxyURL) {
				return &Client{config: config, proxyError: errors.New("invalid or unsupported REST proxy")}
			}
			transport := &http.Transport{Proxy: http.ProxyURL(proxyURL)}
			if strings.HasPrefix(proxyURL.Scheme, "socks4") {
				transport.Proxy = nil
				transport.DialContext = socks4Dialer(proxyURL.Host, proxyURL.Scheme == "socks4a")
			}
			httpClient = &http.Client{Transport: transport}
		}
	}
	// Preserve the caller's transport, cookie jar and timeout without mutating
	// a shared client or replaying credentials and bodies on redirects.
	restClient := &http.Client{
		Transport: httpClient.Transport, Jar: httpClient.Jar, Timeout: httpClient.Timeout,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}
	return &Client{config: config, http: restClient, limiter: newRateLimiter()}
}

func (c *Client) Endpoint(path string) string {
	path = strings.TrimLeft(path, "/")
	return strings.TrimRight(c.config.BaseURL, "/") + "/v" + c.config.APIVersion + "/" + path
}

func (c *Client) NewRequest(ctx context.Context, method string, path string, body any) (*http.Request, error) {
	var reader io.Reader
	if c.proxyError != nil {
		return nil, c.proxyError
	}
	var payload []byte
	if body != nil {
		encoded, err := json.Marshal(body)
		if err != nil {
			return nil, err
		}
		payload = encoded
		reader = bytes.NewReader(payload)
	}
	req, err := http.NewRequestWithContext(ctx, method, c.Endpoint(path), reader)
	if err != nil {
		return nil, err
	}
	c.setHeaders(req, body != nil)
	return req, nil
}

func (c *Client) setHeaders(req *http.Request, hasBody bool) {
	req.Header.Set("Authorization", "Bot "+c.config.Token)
	req.Header.Set("User-Agent", UserAgent)
	req.Header.Set("Accept", "application/json")
	if hasBody {
		req.Header.Set("Content-Type", "application/json")
	}
}

// DoJSON performs a JSON request/response cycle against a Discord route with
// rate limiting and retries. out may be nil for endpoints without a body.
func (c *Client) DoJSON(ctx context.Context, method string, path string, body any, out any) error {
	return c.requestData(ctx, method, path, body, out, "")
}

func (c *Client) requestData(ctx context.Context, method string, path string, body any, out any, bearer string) error {
	if c.metrics != nil {
		start := time.Now()
		defer func() { c.metrics.observe(time.Since(start)) }()
	}
	if c.proxyError != nil {
		return c.proxyError
	}
	var payload []byte
	wire, custom := body.(wireBody)
	if custom {
		payload = wire.data
	} else if body != nil {
		encoded, err := json.Marshal(body)
		if err != nil {
			return err
		}
		payload = encoded
	}

	key := routeBucketKey(method, path)
	backoff := 500 * time.Millisecond
	attempts := c.config.MaxRetries + 1
	var lastErr error

	for attempt := 0; attempt < attempts; attempt++ {
		if err := c.limiter.wait(ctx, key); err != nil {
			return err
		}
		var reader io.Reader
		if payload != nil {
			reader = bytes.NewReader(payload)
		}
		req, err := http.NewRequestWithContext(ctx, method, c.Endpoint(path), reader)
		if err != nil {
			return err
		}
		c.setHeaders(req, payload != nil)
		if strings.HasPrefix(path, "/webhooks/") && strings.Contains(strings.TrimPrefix(path, "/webhooks/"), "/") {
			req.Header.Del("Authorization")
		}
		if custom {
			req.Header.Set("Content-Type", wire.contentType)
			if wire.event != "" {
				req.Header.Set("X-GitHub-Event", wire.event)
			}
		}
		if _, ok := out.(*csvTargets); ok {
			req.Header.Set("Accept", "text/csv")
		}
		if bearer != "" {
			req.Header.Set("Authorization", "Bearer "+bearer)
		}
		if _, ok := out.(*widgetPNG); ok {
			req.Header.Set("Accept", "image/png")
		}

		resp, err := c.http.Do(req)
		if c.metrics != nil {
			status := 0
			if resp != nil {
				status = resp.StatusCode
			}
			c.metrics.attempt(status, attempt > 0)
		}
		if err != nil {
			if ctx.Err() != nil {
				return ctx.Err()
			}
			lastErr = err
			if err := sleepContext(ctx, backoff); err != nil {
				return err
			}
			backoff *= 2
			continue
		}
		respBody, readErr := io.ReadAll(resp.Body)
		resp.Body.Close()
		c.limiter.update(key, resp.Header)

		switch {
		case resp.StatusCode == http.StatusTooManyRequests:
			delay := c.limiter.handle429(key, resp.Header, respBody)
			lastErr = decodeAPIError(resp.StatusCode, respBody)
			if err := sleepContext(ctx, delay); err != nil {
				return err
			}
		case resp.StatusCode >= 500:
			lastErr = decodeAPIError(resp.StatusCode, respBody)
			if err := sleepContext(ctx, backoff); err != nil {
				return err
			}
			backoff *= 2
		case resp.StatusCode >= 200 && resp.StatusCode < 300:
			if out == nil || resp.StatusCode == http.StatusNoContent || len(respBody) == 0 {
				return nil
			}
			if readErr != nil {
				return readErr
			}
			if data, ok := out.(*csvTargets); ok {
				*data = respBody
				return nil
			}
			if data, ok := out.(*widgetPNG); ok {
				*data = respBody
				return nil
			}
			return json.Unmarshal(respBody, out)
		default:
			return decodeAPIError(resp.StatusCode, respBody)
		}
	}
	return lastErr
}

func decodeAPIError(statusCode int, body []byte) *APIError {
	apiErr := &APIError{StatusCode: statusCode, Body: string(body)}
	var decoded struct {
		Code    int    `json:"code"`
		Message string `json:"message"`
	}
	if json.Unmarshal(body, &decoded) == nil {
		apiErr.Code = decoded.Code
		apiErr.Message = decoded.Message
	}
	return apiErr
}

// --------------------------------------------------------------------- //
// Users                                                                 //
// --------------------------------------------------------------------- //

func (c *Client) GetCurrentUser(ctx context.Context) (User, error) {
	var payload User
	err := c.DoJSON(ctx, http.MethodGet, "/users/@me", nil, &payload)
	return payload, err
}

// --------------------------------------------------------------------- //
// Channels                                                              //
// --------------------------------------------------------------------- //

func (c *Client) FetchChannel(ctx context.Context, channelID string) (Channel, error) {
	var payload Channel
	err := c.DoJSON(ctx, http.MethodGet, "/channels/"+channelID, nil, &payload)
	return payload, err
}

// ModifyChannel patches channel settings; params holds only the fields to
// change (e.g. {"name": "renamed"}).
func (c *Client) ModifyChannel(ctx context.Context, channelID string, params map[string]any) (Channel, error) {
	var payload Channel
	err := c.DoJSON(ctx, http.MethodPatch, "/channels/"+channelID, params, &payload)
	return payload, err
}

func (c *Client) DeleteChannel(ctx context.Context, channelID string) error {
	return c.DoJSON(ctx, http.MethodDelete, "/channels/"+channelID, nil, nil)
}

// --------------------------------------------------------------------- //
// Messages                                                              //
// --------------------------------------------------------------------- //

func (c *Client) SendMessage(ctx context.Context, channelID string, message MessagePayload) (Message, error) {
	var payload Message
	err := c.DoJSON(ctx, http.MethodPost, "/channels/"+channelID+"/messages", message, &payload)
	return payload, err
}

func (c *Client) GetMessage(ctx context.Context, channelID, messageID string) (Message, error) {
	var payload Message
	err := c.DoJSON(ctx, http.MethodGet, "/channels/"+channelID+"/messages/"+messageID, nil, &payload)
	return payload, err
}

// GetChannelMessages fetches up to limit (max 100) recent messages.
func (c *Client) GetChannelMessages(ctx context.Context, channelID string, limit int) ([]Message, error) {
	path := "/channels/" + channelID + "/messages"
	if limit > 0 {
		path += "?limit=" + strconv.Itoa(limit)
	}
	var payload []Message
	err := c.DoJSON(ctx, http.MethodGet, path, nil, &payload)
	return payload, err
}

func (c *Client) EditMessage(ctx context.Context, channelID, messageID string, message MessagePayload) (Message, error) {
	var payload Message
	err := c.DoJSON(ctx, http.MethodPatch, "/channels/"+channelID+"/messages/"+messageID, message, &payload)
	return payload, err
}

func (c *Client) DeleteMessage(ctx context.Context, channelID, messageID string) error {
	return c.DoJSON(ctx, http.MethodDelete, "/channels/"+channelID+"/messages/"+messageID, nil, nil)
}

// CreateReaction adds the bot's reaction. emoji is either a unicode emoji or
// "name:id" for custom emoji.
func (c *Client) CreateReaction(ctx context.Context, channelID, messageID, emoji string) error {
	return c.DoJSON(ctx, http.MethodPut, reactionPath(channelID, messageID, emoji)+"/@me", nil, nil)
}

// CreateSuperReaction uses Discord's undocumented burst flag.
func (c *Client) CreateSuperReaction(ctx context.Context, channelID, messageID, emoji string) error {
	return c.DoJSON(ctx, http.MethodPut, reactionPath(channelID, messageID, emoji)+"/@me?burst=true", nil, nil)
}

func (c *Client) DeleteOwnReaction(ctx context.Context, channelID, messageID, emoji string) error {
	return c.DoJSON(ctx, http.MethodDelete, reactionPath(channelID, messageID, emoji)+"/@me", nil, nil)
}

func (c *Client) DeleteUserReaction(ctx context.Context, channelID, messageID, emoji, userID string) error {
	return c.DoJSON(ctx, http.MethodDelete, reactionPath(channelID, messageID, emoji)+"/"+userID, nil, nil)
}

func (c *Client) DeleteAllReactions(ctx context.Context, channelID, messageID string) error {
	return c.DoJSON(ctx, http.MethodDelete, "/channels/"+channelID+"/messages/"+messageID+"/reactions", nil, nil)
}

func reactionPath(channelID, messageID, emoji string) string {
	return "/channels/" + channelID + "/messages/" + messageID + "/reactions/" + strings.ReplaceAll(url.PathEscape(emoji), ":", "%3A")
}

// --------------------------------------------------------------------- //
// Guilds                                                                //
// --------------------------------------------------------------------- //

func (c *Client) FetchGuild(ctx context.Context, guildID string) (Guild, error) {
	var payload Guild
	err := c.DoJSON(ctx, http.MethodGet, "/guilds/"+guildID, nil, &payload)
	return payload, err
}

func (c *Client) GetGuildChannels(ctx context.Context, guildID string) ([]Channel, error) {
	var payload []Channel
	err := c.DoJSON(ctx, http.MethodGet, "/guilds/"+guildID+"/channels", nil, &payload)
	return payload, err
}

func (c *Client) GetGuildRoles(ctx context.Context, guildID string) ([]Role, error) {
	var payload []Role
	err := c.DoJSON(ctx, http.MethodGet, "/guilds/"+guildID+"/roles", nil, &payload)
	return payload, err
}

func (c *Client) GetGuildMember(ctx context.Context, guildID, userID string) (Member, error) {
	var payload Member
	err := c.DoJSON(ctx, http.MethodGet, "/guilds/"+guildID+"/members/"+userID, nil, &payload)
	return payload, err
}

// ListGuildMembers pages through guild members; after is the highest user id
// from the previous page ("" for the first page).
func (c *Client) ListGuildMembers(ctx context.Context, guildID string, limit int, after string) ([]Member, error) {
	query := url.Values{}
	if limit > 0 {
		query.Set("limit", strconv.Itoa(limit))
	}
	if after != "" {
		query.Set("after", after)
	}
	path := "/guilds/" + guildID + "/members"
	if encoded := query.Encode(); encoded != "" {
		path += "?" + encoded
	}
	var payload []Member
	err := c.DoJSON(ctx, http.MethodGet, path, nil, &payload)
	return payload, err
}

// --------------------------------------------------------------------- //
// Interactions                                                          //
// --------------------------------------------------------------------- //

// CreateInteractionResponse answers an interaction within its 3s window.
func (c *Client) CreateInteractionResponse(ctx context.Context, interactionID, token string, response InteractionResponse) error {
	return c.DoJSON(ctx, http.MethodPost, "/interactions/"+interactionID+"/"+token+"/callback", response, nil)
}

func (c *Client) CreateFollowupMessage(ctx context.Context, applicationID, token string, message MessagePayload) (Message, error) {
	var payload Message
	err := c.DoJSON(ctx, http.MethodPost, "/webhooks/"+applicationID+"/"+url.PathEscape(token), message, &payload)
	return payload, err
}

func (c *Client) EditOriginalInteractionResponse(ctx context.Context, applicationID, token string, message MessagePayload) (Message, error) {
	var payload Message
	err := c.DoJSON(ctx, http.MethodPatch, "/webhooks/"+applicationID+"/"+url.PathEscape(token)+"/messages/@original", message, &payload)
	return payload, err
}

func (c *Client) DeleteOriginalInteractionResponse(ctx context.Context, applicationID, token string) error {
	return c.DoJSON(ctx, http.MethodDelete, "/webhooks/"+applicationID+"/"+url.PathEscape(token)+"/messages/@original", nil, nil)
}

// --------------------------------------------------------------------- //
// Webhooks                                                              //
// --------------------------------------------------------------------- //

// ExecuteWebhook posts through a webhook. With wait=true Discord returns the
// created message; otherwise the returned Message is zero.
func (c *Client) ExecuteWebhook(ctx context.Context, webhookID, token string, message MessagePayload, wait bool) (Message, error) {
	path := "/webhooks/" + webhookID + "/" + url.PathEscape(token)
	var payload Message
	if wait {
		err := c.DoJSON(ctx, http.MethodPost, path+"?wait=true", message, &payload)
		return payload, err
	}
	err := c.DoJSON(ctx, http.MethodPost, path, message, nil)
	return payload, err
}

// --------------------------------------------------------------------- //
// Threads                                                               //
// --------------------------------------------------------------------- //

type ThreadPayload struct {
	Name                string `json:"name"`
	AutoArchiveDuration int    `json:"auto_archive_duration,omitempty"`
	Type                int    `json:"type,omitempty"`
	Invitable           *bool  `json:"invitable,omitempty"`
	RateLimitPerUser    int    `json:"rate_limit_per_user,omitempty"`
}

func (c *Client) StartThreadWithMessage(ctx context.Context, channelID, messageID string, thread ThreadPayload) (Channel, error) {
	var payload Channel
	err := c.DoJSON(ctx, http.MethodPost, "/channels/"+channelID+"/messages/"+messageID+"/threads", thread, &payload)
	return payload, err
}

func (c *Client) StartThreadWithoutMessage(ctx context.Context, channelID string, thread ThreadPayload) (Channel, error) {
	var payload Channel
	err := c.DoJSON(ctx, http.MethodPost, "/channels/"+channelID+"/threads", thread, &payload)
	return payload, err
}

func (c *Client) JoinThread(ctx context.Context, channelID string) error {
	return c.DoJSON(ctx, http.MethodPut, "/channels/"+channelID+"/thread-members/@me", nil, nil)
}

func (c *Client) LeaveThread(ctx context.Context, channelID string) error {
	return c.DoJSON(ctx, http.MethodDelete, "/channels/"+channelID+"/thread-members/@me", nil, nil)
}

// --------------------------------------------------------------------- //
// Application commands                                                  //
// --------------------------------------------------------------------- //

func (c *Client) ListGlobalCommands(ctx context.Context, applicationID string) ([]map[string]any, error) {
	var payload []map[string]any
	err := c.DoJSON(ctx, http.MethodGet, "/applications/"+applicationID+"/commands", nil, &payload)
	return payload, err
}

func (c *Client) BulkOverwriteGlobalCommands(
	ctx context.Context,
	applicationID string,
	commands []map[string]any,
) ([]map[string]any, error) {
	var payload []map[string]any
	err := c.DoJSON(ctx, http.MethodPut, "/applications/"+applicationID+"/commands", commands, &payload)
	return payload, err
}

func (c *Client) ListGuildCommands(ctx context.Context, applicationID string, guildID string) ([]map[string]any, error) {
	var payload []map[string]any
	err := c.DoJSON(ctx, http.MethodGet, "/applications/"+applicationID+"/guilds/"+guildID+"/commands", nil, &payload)
	return payload, err
}

func (c *Client) BulkOverwriteGuildCommands(
	ctx context.Context,
	applicationID string,
	guildID string,
	commands []map[string]any,
) ([]map[string]any, error) {
	var payload []map[string]any
	err := c.DoJSON(ctx, http.MethodPut, "/applications/"+applicationID+"/guilds/"+guildID+"/commands", commands, &payload)
	return payload, err
}

// ReactionQuery selects one page. A zero limit uses Discord's default of 25.
type ReactionQuery struct {
	Limit     int
	After     uint64
	SuperOnly bool
}

func (c *Client) ListReactions(ctx context.Context, channelID, messageID, emoji string, q ReactionQuery) ([]User, error) {
	if q.Limit < 0 || q.Limit > 100 {
		return nil, errors.New("reaction limit must be 1..100 or zero for default")
	}
	params := url.Values{"type": {"0"}}
	if q.SuperOnly {
		params.Set("type", "1")
	}
	if q.After != 0 {
		params.Set("after", strconv.FormatUint(q.After, 10))
	}
	if q.Limit != 0 {
		params.Set("limit", strconv.Itoa(q.Limit))
	}
	var users []User
	err := c.DoJSON(ctx, http.MethodGet, reactionPath(channelID, messageID, emoji)+"?"+params.Encode(), nil, &users)
	return users, err
}

// ClearEmoji removes all votes for one emoji. Requires Manage Messages.
func (c *Client) ClearEmoji(ctx context.Context, channelID, messageID, emoji string) error {
	return c.DoJSON(ctx, http.MethodDelete, reactionPath(channelID, messageID, emoji), nil, nil)
}

// GetMessages uses the same name as the Python and Rust history helpers.
func (c *Client) GetMessages(ctx context.Context, channelID string, limit int) ([]Message, error) {
	return c.GetChannelMessages(ctx, channelID, limit)
}

type widgetPNG []byte

func (c *Client) bearerGet(ctx context.Context, path, token string) (map[string]any, error) {
	if token == "" || strings.ContainsAny(token, " \t\n\r") {
		return nil, errors.New("expected an OAuth2 access token")
	}
	var data map[string]any
	err := c.requestData(ctx, "GET", path, nil, &data, token)
	return data, err
}

func (c *Client) GetCurrentAuthorization(ctx context.Context, token string) (map[string]any, error) {
	return c.bearerGet(ctx, "/oauth2/@me", token)
}
func (c *Client) GetUserInfo(ctx context.Context, token string) (map[string]any, error) {
	return c.bearerGet(ctx, "/oauth2/userinfo", token)
}
func (c *Client) GetBotApplicationInfo(ctx context.Context) (map[string]any, error) {
	var data map[string]any
	err := c.DoJSON(ctx, "GET", "/oauth2/applications/@me", nil, &data)
	return data, err
}
func (c *Client) GetGuildWidgetPNG(ctx context.Context, guildID, style string) ([]byte, error) {
	if _, err := strconv.ParseUint(guildID, 10, 64); err != nil {
		return nil, err
	}
	switch style {
	case "shield", "banner1", "banner2", "banner3", "banner4":
	default:
		return nil, errors.New("unknown widget style")
	}
	var data widgetPNG
	if err := c.requestData(ctx, "GET", "/guilds/"+guildID+"/widget.png?style="+style, nil, &data, ""); err != nil {
		return nil, err
	}
	if !bytes.HasPrefix(data, []byte("\x89PNG\r\n\x1a\n")) {
		return nil, errors.New("expected a PNG widget")
	}
	return data, nil
}
