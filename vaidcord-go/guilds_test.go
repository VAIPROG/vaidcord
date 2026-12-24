package vaidcord

import (
	"context"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"
)

type checkAccess struct {
	blocked string
	key     *DataKey[string]
}

func (a checkAccess) Handle(next Handler, e Event, ctx context.Context) error {
	if e.Message.Content == a.blocked {
		return nil
	}
	return a.key.Provide(func(context.Context, Event) (string, error) { return "allowed", nil })(ctx, e, next)
}
func TestClassLayer(t *testing.T) {
	r := NewRouter("access")
	key := NewDataKey[string]()
	r.UseLayer(checkAccess{"blocked", key})
	hits := 0
	r.OnMessageCreate().Handle(func(ctx context.Context, m Message) error {
		hits++
		if v, ok := key.Get(ctx); !ok || v != "allowed" || m.Content == "blocked" {
			t.Fatal(m, v)
		}
		return nil
	})
	d := NewDispatcher()
	d.Include(r)
	for _, s := range []string{"blocked", "ok"} {
		if err := d.Dispatch(t.Context(), Event{Type: EventMessageCreate, Message: &Message{Content: s}}); err != nil {
			t.Fatal(err)
		}
	}
	if hits != 1 {
		t.Fatal(hits)
	}
}

func TestMockGuilds(t *testing.T) {
	if os.Getenv("MOCKCORD_TEST") == "" {
		t.Skip("requires loopback MockCord")
	}
	ctx := t.Context()
	m := NewMockCord()
	check := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	a, err := m.CreateGuild(ctx, "North")
	check(err)
	b, err := m.CreateGuild(ctx, "South")
	check(err)
	if a == b {
		t.Fatal("shared guild")
	}
	for n, tier := range map[uint32]int{0: 0, 1: 0, 2: 1, 6: 1, 7: 2, 13: 2, 14: 3} {
		data, err := m.SetBoosts(ctx, a, n)
		check(err)
		if data["premium_tier"] != float64(tier) {
			t.Fatal(data)
		}
	}
	if _, err = m.SetBoosts(ctx, "..", 2); err == nil {
		t.Fatal("invalid guild")
	}
	if _, err = m.CreateVoiceChannel(ctx, "..", "Live"); err == nil {
		t.Fatal("invalid guild")
	}
	_, err = m.CreateVoiceChannel(ctx, a, "Stage")
	check(err)
	_, err = m.CreateVoiceChannel(ctx, a, "Backstage")
	check(err)
	api := m.API()
	data, err := api.ModifyGuild(ctx, a, map[string]any{"name": "Radio", "description": "Live"})
	check(err)
	if data["name"] != "Radio" {
		t.Fatal(data)
	}
	room, err := api.CreateGuildChannel(ctx, a, map[string]any{"name": "news"})
	check(err)
	id := room["id"].(string)
	channels, err := api.GetGuildChannels(ctx, a)
	check(err)
	if len(channels) != 3 {
		t.Fatal(channels)
	}
	channels, err = api.GetGuildChannels(ctx, b)
	check(err)
	if len(channels) != 0 {
		t.Fatal("leaked channels")
	}
	msg, err := m.InjectMessage(ctx, id, "42", "announce")
	check(err)
	label := "start"
	state, err := m.ReportState(ctx, msg, FSMScopeMember, nil, &label)
	check(err)
	if state.GuildID != a {
		t.Fatal(state)
	}
	states, err := m.States(ctx)
	check(err)
	if len(states) == 0 {
		t.Fatal("missing state")
	}
	events, err := m.Events(ctx)
	check(err)
	if len(events) == 0 {
		t.Fatal("missing events")
	}
	check(m.IndexPending(ctx, 1, 0))
	for guild, want := range map[string]int{a: 1, b: 0} {
		count := 0
		for hit, err := range api.IterSearchHits(ctx, guild, SearchGuildMessagesQuery{Content: QueryParam("announce"), Limit: QueryParam(uint64(2))}) {
			check(err)
			count++
			if hit["id"] != msg.ID {
				t.Fatal(hit)
			}
		}
		if count != want {
			t.Fatal(count, want)
		}
	}
	for _, q := range []SearchGuildMessagesQuery{{Offset: QueryParam(uint64(9999))}, {SortBy: QueryParam("invalid")}} {
		for _, err := range api.IterSearchHits(ctx, a, q) {
			if err == nil {
				t.Fatal("accepted invalid search")
			}
		}
	}
	messages, err := api.GetMessages(ctx, id, 5)
	check(err)
	if len(messages) != 1 {
		t.Fatal(messages)
	}
	count, err := m.ResetChannel(ctx, id)
	check(err)
	if count != 1 {
		t.Fatal(count)
	}
	check(m.DropConnection(ctx, true))
	check(m.HTTPError(ctx, 503))
	check(m.ClearFaults(ctx))
}

func TestChatRejectsInvalidRoutes(t *testing.T) {
	ctx := t.Context()
	chat := NewMockCord().API().Chat("../")
	_, a := chat.Say(ctx, "a")
	_, b := chat.Reply(ctx, "1", "b")
	_, c := chat.Edit(ctx, "1", "c")
	_, d := chat.Get(ctx, "1")
	for _, err := range []error{a, b, c, d, chat.Typing(ctx), chat.React(ctx, "1", "a"), chat.SuperReact(ctx, "1", "a"), chat.Unreact(ctx, "1", "a"), chat.Pin(ctx, "1"), chat.Unpin(ctx, "1"), chat.Delete(ctx, "1")} {
		if err != errChatID {
			t.Fatal(err)
		}
	}
}

func TestFormattedAnnouncement(t *testing.T) {
	body := strings.Join([]string{Italic("live"), Underline("host"), Strikethrough("old"), Spoiler("guest"), Quote("a\nb"), MentionUser("1"), MentionRole("2"), RelativeTime(42), MessageLink("1", "2", "3")}, " ")
	if body != "*live* __host__ ~~old~~ ||guest|| > a\n> b <@1> <@&2> <t:42:R> https://discord.com/channels/1/2/3" {
		t.Fatal(body)
	}
	if InlineCode("tick") != "`tick`" || CodeBlock("abc", "go") != "```go\nabc\n```" || CodeBlock("abc", "") != "```\nabc\n```" {
		t.Fatal("code formatting")
	}
	for code, want := range map[int]string{4004: "fatal", 4007: "reidentify", 1001: "resume"} {
		e := &GatewayClosedError{Code: code, Reason: "shutdown"}
		if e.Action().String() != want || !strings.Contains(e.Error(), "shutdown") {
			t.Fatal(e)
		}
	}
}

func TestMultipartWebhook(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "" || r.URL.Query().Get("thread_id") != "42" || r.URL.Query().Get("with_components") != "true" || r.URL.Query().Get("wait") != "true" {
			t.Error("unexpected webhook options")
		}
		f, h, err := r.FormFile("files[0]")
		if err != nil {
			t.Error(err)
			return
		}
		defer f.Close()
		b, err := io.ReadAll(f)
		if err != nil || string(b) != "payload" || h.Filename != "file.txt" {
			t.Error("bad attachment", err)
		}
		if !strings.Contains(r.FormValue("payload_json"), "allowed_mentions") {
			t.Error("missing mention policy")
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"id":"42","content":"ok"}`))
	}))
	defer server.Close()
	api := NewClient(Config{Token: "local", BaseURL: server.URL + "/api"}, server.Client())
	h := api.Webhook("7", "private").Thread("42").WithComponents(true).Wait(true)
	if strings.Contains(h.String(), "private") {
		t.Fatal("credential disclosed")
	}
	ctx := t.Context()
	msg, err := h.File("file.txt", []byte("payload")).Send(ctx, "hello")
	if err != nil || msg.ID != "42" {
		t.Fatal(msg, err)
	}
	if _, err := h.File("a\nb", nil).Send(ctx, "bad"); err == nil {
		t.Fatal("invalid file name")
	}
	if _, err := h.Thread("x").Fetch(ctx); err == nil {
		t.Fatal("invalid thread")
	}
	if _, err := h.GetMessage(ctx, "x"); err == nil {
		t.Fatal("invalid message")
	}
	if err := h.GitHub(ctx, "", nil); err == nil {
		t.Fatal("missing event")
	}
}

func TestInteractionLifecycle(t *testing.T) {
	paths := []string{"PATCH /mock/users/42", "POST /mock/click", "POST /webhooks/7/a%2Fb", "PATCH /webhooks/7/a%2Fb/messages/@original", "DELETE /webhooks/7/a%2Fb/messages/@original"}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		got := r.Method + " " + strings.TrimPrefix(r.URL.EscapedPath(), "/v10")
		if len(paths) == 0 || got != paths[0] {
			t.Error(got)
			w.WriteHeader(400)
			return
		}
		paths = paths[1:]
		if r.Method == "DELETE" {
			w.WriteHeader(204)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		io.WriteString(w, `{"id":"42"}`)
	}))
	defer server.Close()
	api := NewClient(Config{Token: "local", BaseURL: server.URL}, server.Client())
	m := &MockCord{api: api}
	ctx := t.Context()
	for _, id := range []string{"0", "01", "../"} {
		if _, err := m.SetProfile(ctx, id, nil); err == nil {
			t.Fatal(id)
		}
	}
	if p, err := m.SetProfile(ctx, "42", map[string]any{"bio": nil}); err != nil || p["id"] != "42" {
		t.Fatal(p, err)
	}
	if _, err := m.ClickButton(ctx, "123", "5", "vote", "42"); err != nil {
		t.Fatal(err)
	}
	for _, send := range []func(context.Context, string, string, MessagePayload) (Message, error){api.CreateFollowupMessage, api.EditOriginalInteractionResponse} {
		if msg, err := send(ctx, "7", "a/b", MessagePayload{}); err != nil || msg.ID != "42" {
			t.Fatal(msg, err)
		}
	}
	if err := api.DeleteOriginalInteractionResponse(ctx, "7", "a/b"); err != nil || len(paths) != 0 {
		t.Fatal(paths, err)
	}
}

func TestBotCompositionAndScopedState(t *testing.T) {
	d := NewDispatcher()
	b := NewBot(BotConfig{Config: NewMockCord().Config()}, WithDispatcher(d), WithBotErrorHandler(func(context.Context, EventMeta, error) { t.Error("unexpected error") }))
	if b.Dispatcher() != d {
		t.Fatal("dispatcher replaced")
	}
	var p pollingConfig
	WithDropPendingUpdates(true)(&p)
	WithGatewayOptions(WithGatewayPresence(PresenceUpdate{Status: "idle"}), WithGatewayDialer(nil))(&p)
	g := NewGateway(b.API(), IntentsDefault, p.gatewayOptions...)
	if !p.dropPendingUpdates || g.identifyPresence.Status != "idle" || g.dialer != nil || g.Sequence() != 0 || !IntentsDefault.Has(IntentGuilds) {
		t.Fatal("gateway options")
	}
	if g.SetVoiceMuted("invalid", "123", true, true) == nil || g.SetVoiceMuted("999", "123", true, true) == nil {
		t.Fatal("expected voice error")
	}
	r := NewRouter("moderation")
	if r.Name() != "moderation" || ComponentID("vote")(Interaction{}) {
		t.Fatal("route configuration")
	}
	r.OnInteractionCreate(ComponentID("vote")).Name("vote").Handle(func(context.Context, Interaction) error { return nil })
	r.OnMessageUpdate().Name("edit").Handle(func(context.Context, Message) error { return nil })
	for _, route := range []*RouteBuilder{r.OnReaction("ok"), r.OnReactionRemove("ok"), r.OnResumed(), r.OnRateLimited()} {
		route.Use(func(Event) bool { return true }).Handle(func(context.Context, Event) error { return nil })
	}
	b.Include(r)
	f := FSMContext{Storage: NewMemoryFSMStorage()}
	ctx := t.Context()
	values := map[string]any{"team": "blue"}
	if err := f.SetData(ctx, values); err != nil {
		t.Fatal(err)
	}
	values["team"] = "red"
	got, err := f.GetData(ctx)
	if err != nil || got["team"] != "blue" {
		t.Fatal(got, err)
	}
	if err := f.SetData(ctx, nil); err != nil {
		t.Fatal(err)
	}
	if got, err := f.GetData(ctx); err != nil || len(got) > 0 {
		t.Fatal(got, err)
	}
}

func TestWebhookWaitAndRetry(t *testing.T) {
	for _, raw := range []string{"{}", "not json", `{"retry_after":-1}`} {
		if _, ok := retryAfterFromBody([]byte(raw)); ok {
			t.Error(raw)
		}
	}
	if n, ok := retryAfterFromBody([]byte(`{"retry_after":0.25}`)); !ok || n != 0.25 {
		t.Fatal(n)
	}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/api/v10/webhooks/7/a%2Fb" && r.URL.EscapedPath() != "/api/v10/webhooks/7/a%2Fb" {
			t.Error(r.URL)
		}
		if r.URL.Query().Get("wait") == "true" {
			io.WriteString(w, `{"id":"123"}`)
		} else {
			w.WriteHeader(204)
		}
	}))
	defer server.Close()
	c := NewClient(Config{BaseURL: server.URL + "/api", Token: "test"}, server.Client())
	req, err := c.NewRequest(t.Context(), "GET", "/channels/123", nil)
	if err != nil || req.URL.Path != "/api/v10/channels/123" {
		t.Fatal(req, err)
	}
	for _, wait := range []bool{true, false} {
		msg, err := c.ExecuteWebhook(t.Context(), "7", "a/b", MessagePayload{}, wait)
		if err != nil || (msg.ID == "123") != wait {
			t.Fatal(msg, err)
		}
	}
}
