package vaidcord

import (
	"bytes"
	"context"
	"encoding/csv"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"mime/multipart"
	"net/http"
	"net/textproto"
	"net/url"
	"strconv"
	"strings"
)

type csvTargets []byte

type wireBody struct {
	data        []byte
	contentType string
	event       string
}

func validID(s string) bool {
	id, err := strconv.ParseUint(s, 10, 64)
	return err == nil && id > 0 && strconv.FormatUint(id, 10) == s
}

func inviteTargetsPath(code string) (string, error) {
	if code == "" || code == "." || code == ".." {
		return "", errors.New("invalid invite code")
	}
	return "/invites/" + url.PathEscape(code) + "/target-users", nil
}

func (c *Client) GetInviteTargetUsers(ctx context.Context, code string) ([]string, error) {
	path, err := inviteTargetsPath(code)
	if err != nil {
		return nil, err
	}
	var data csvTargets
	if err = c.DoJSON(ctx, "GET", path, nil, &data); err != nil {
		return nil, err
	}
	r := csv.NewReader(bytes.NewReader(bytes.TrimPrefix(data, []byte("\xef\xbb\xbf"))))
	row, err := r.Read()
	if err != nil || len(row) != 1 || row[0] != "user_id" {
		return nil, errors.New("expected user_id CSV header")
	}
	ids := []string{}
	for {
		row, err = r.Read()
		if err == io.EOF {
			return ids, nil
		}
		if err != nil || !validID(row[0]) {
			return nil, errors.New("invalid user ID in CSV")
		}
		ids = append(ids, row[0])
	}
}

func (c *Client) UpdateInviteTargetUsers(ctx context.Context, code string, users []string) error {
	path, err := inviteTargetsPath(code)
	if err != nil {
		return err
	}
	var data bytes.Buffer
	w := multipart.NewWriter(&data)
	part, err := w.CreatePart(textproto.MIMEHeader{
		"Content-Disposition": {`form-data; name="target_users_file"; filename="users.csv"`},
		"Content-Type":        {"text/csv"},
	})
	if err != nil {
		return err
	}
	io.WriteString(part, "user_id\r\n")
	for _, user := range users {
		if !validID(user) {
			return errors.New("invalid user ID")
		}
		io.WriteString(part, user+"\r\n")
	}
	if err = w.Close(); err != nil {
		return err
	}
	return c.DoJSON(ctx, "PUT", path, wireBody{data: data.Bytes(), contentType: w.FormDataContentType()}, nil)
}

type WebhookClient struct {
	api        *Client
	path       string
	thread     string
	wait       bool
	components *bool
	files      []webhookFile
}

type webhookFile struct {
	name string
	data []byte
}

func (c *Client) Webhook(id, token string) WebhookClient {
	h := WebhookClient{api: c, wait: true}
	if validID(id) && token != "" && token != "." && token != ".." {
		h.path = "/webhooks/" + id + "/" + url.PathEscape(token)
	}
	return h
}

func (h WebhookClient) String() string                            { return "WebhookClient([redacted])" }
func (h WebhookClient) Thread(id string) WebhookClient            { h.thread = id; return h }
func (h WebhookClient) Wait(enabled bool) WebhookClient           { h.wait = enabled; return h }
func (h WebhookClient) WithComponents(enabled bool) WebhookClient { h.components = &enabled; return h }
func (h WebhookClient) File(name string, data []byte) WebhookClient {
	h.files = append(h.files[:len(h.files):len(h.files)], webhookFile{name, data})
	return h
}

func (h WebhookClient) request(ctx context.Context, verb, suffix string, payload any, event string, out any) error {
	if h.path == "" || (h.thread != "" && !validID(h.thread)) {
		return errors.New("invalid webhook credentials or thread")
	}
	q := url.Values{}
	if verb == "POST" {
		q.Set("wait", strconv.FormatBool(h.wait))
	}
	message := strings.HasPrefix(suffix, "/messages/")
	if message {
		mid := strings.TrimPrefix(suffix, "/messages/")
		if mid != "@original" && !validID(mid) {
			return errors.New("invalid message ID")
		}
	}
	if (verb == "POST" || message) && h.thread != "" {
		q.Set("thread_id", h.thread)
	}
	if (verb == "POST" && suffix == "" || verb == "PATCH" && message) && h.components != nil {
		q.Set("with_components", strconv.FormatBool(*h.components))
	}
	path := h.path + suffix
	if len(q) > 0 {
		path += "?" + q.Encode()
	}
	if text, ok := payload.(string); ok {
		payload = map[string]any{"content": text, "allowed_mentions": map[string]any{"parse": []string{}}}
	}
	if payload != nil && (event != "" || len(h.files) > 0 && (message || verb == "POST")) {
		raw, err := json.Marshal(payload)
		if err != nil {
			return err
		}
		if event != "" {
			payload = wireBody{data: raw, event: event, contentType: "application/json"}
		} else {
			var b bytes.Buffer
			w := multipart.NewWriter(&b)
			if err = w.WriteField("payload_json", string(raw)); err != nil {
				return err
			}
			for i, f := range h.files {
				if strings.ContainsAny(f.name, "\r\n") {
					return errors.New("invalid file name")
				}
				part, err := w.CreateFormFile(fmt.Sprintf("files[%d]", i), f.name)
				if err != nil {
					return err
				}
				if _, err = part.Write(f.data); err != nil {
					return err
				}
			}
			if err = w.Close(); err != nil {
				return err
			}
			payload = wireBody{data: b.Bytes(), contentType: w.FormDataContentType()}
		}
	}
	return h.api.DoJSON(ctx, verb, path, payload, out)
}

func (h WebhookClient) Fetch(ctx context.Context) (map[string]any, error) {
	var result map[string]any
	err := h.request(ctx, http.MethodGet, "", nil, "", &result)
	return result, err
}
func (h WebhookClient) Modify(ctx context.Context, fields map[string]any) (map[string]any, error) {
	var result map[string]any
	err := h.request(ctx, "PATCH", "", fields, "", &result)
	return result, err
}
func (h WebhookClient) Delete(ctx context.Context) error {
	return h.request(ctx, "DELETE", "", nil, "", nil)
}
func (h WebhookClient) Send(ctx context.Context, body any) (Message, error) {
	var m Message
	err := h.request(ctx, "POST", "", body, "", &m)
	return m, err
}
func (h WebhookClient) GitHub(ctx context.Context, event string, body any) error {
	if event == "" {
		return errors.New("missing GitHub event")
	}
	return h.request(ctx, "POST", "/github", body, event, nil)
}
func (h WebhookClient) Slack(ctx context.Context, body any) (map[string]any, error) {
	var result map[string]any
	err := h.request(ctx, "POST", "/slack", body, "", &result)
	return result, err
}
func (h WebhookClient) GetMessage(ctx context.Context, id string) (Message, error) {
	var m Message
	err := h.request(ctx, "GET", "/messages/"+id, nil, "", &m)
	return m, err
}
func (h WebhookClient) Edit(ctx context.Context, id string, body any) (Message, error) {
	var m Message
	err := h.request(ctx, "PATCH", "/messages/"+id, body, "", &m)
	return m, err
}
func (h WebhookClient) DeleteMessage(ctx context.Context, id string) error {
	return h.request(ctx, "DELETE", "/messages/"+id, nil, "", nil)
}
func (h WebhookClient) Original(ctx context.Context) (Message, error) {
	return h.GetMessage(ctx, "@original")
}
func (h WebhookClient) EditOriginal(ctx context.Context, body any) (Message, error) {
	return h.Edit(ctx, "@original", body)
}
func (h WebhookClient) DeleteOriginal(ctx context.Context) error {
	return h.DeleteMessage(ctx, "@original")
}
