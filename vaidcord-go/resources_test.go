package vaidcord

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func TestResourceContracts(t *testing.T) {
	schema, err := os.ReadFile("../tools/models.json")
	if err != nil {
		t.Fatal(err)
	}
	var models map[string]struct {
		Example json.RawMessage
		Routes  map[string]json.RawMessage
	}
	if err := json.Unmarshal(schema, &models); err != nil {
		t.Fatal(err)
	}
	examples := map[string]string{}
	for _, model := range models {
		for op := range model.Routes {
			examples[op] = string(model.Example)
		}
	}
	routes, err := os.ReadFile("../tools/routes.txt")
	if err != nil {
		t.Fatal(err)
	}
	extra, err := os.ReadFile("../tools/go-extra.txt")
	if err != nil {
		t.Fatal(err)
	}
	routes = append(routes, extra...)
	slot := regexp.MustCompile(`\{\w+\}`)
	for _, row := range strings.Split(strings.TrimSpace(string(routes)), "\n") {
		fields := strings.Fields(row)
		t.Run(fields[0], func(t *testing.T) {
			args := []reflect.Value{reflect.ValueOf(context.Background())}
			path := slot.ReplaceAllStringFunc(fields[2], func(slot string) string {
				if strings.HasSuffix(slot, "_code}") || slot == "{provider_type}" || slot == "{provider_issued_user_id}" {
					args = append(args, reflect.ValueOf("a/b ?#%猫"))
					return "a%2Fb%20%3F%23%25%E7%8C%AB"
				}
				id := fmt.Sprint(100 + len(args))
				args = append(args, reflect.ValueOf(id))
				return id
			})
			if fields[3] == "body" {
				args = append(args, reflect.ValueOf(map[string]any{"name": "test"}))
			}
			expected := url.Values{}
			calls := 0
			transport := roundTripFunc(func(r *http.Request) (*http.Response, error) {
				calls++
				if r.Method != fields[1] || r.URL.EscapedPath() != "/api/v10"+path {
					t.Fatalf("unexpected %s %s", r.Method, r.URL)
				}
				if r.URL.RawQuery != expected.Encode() {
					t.Fatalf("query %q, want %q", r.URL.RawQuery, expected.Encode())
				}
				if fields[3] == "body" {
					body, err := io.ReadAll(r.Body)
					if err != nil || string(body) != `{"name":"test"}` {
						t.Fatalf("body %q, error %v", body, err)
					}
				} else if r.Body != nil {
					t.Fatal("unexpected body")
				}
				status, response := 200, `{"id":"42"}`
				if calls == 2 {
					response = examples[fields[0]]
				}
				switch fields[4] {
				case "list":
					response = "[" + response + "]"
				case "empty":
					status, response = 204, ""
				}
				return &http.Response{StatusCode: status, Header: http.Header{}, Body: io.NopCloser(strings.NewReader(response))}, nil
			})
			client := NewClient(Config{Token: "test"}, &http.Client{Transport: transport})
			name := ""
			for _, part := range strings.Split(fields[0], "_") {
				switch part {
				case "sku", "url", "id":
					name += strings.ToUpper(part)
				default:
					name += strings.ToUpper(part[:1]) + part[1:]
				}
			}
			method := reflect.ValueOf(client).MethodByName(name)
			if !method.IsValid() {
				t.Fatalf("missing %s", name)
			}
			if len(fields) > 5 {
				opts := reflect.New(method.Type().In(len(args))).Elem()
				for i, field := range fields[5:] {
					key, kind, _ := strings.Cut(field, ":")
					var sample any
					switch strings.TrimSuffix(kind, "!") {
					case "ids":
						sample = []string{"42", "43"}
					case "strings":
						sample = []string{"a+b", "cat"}
					case "uint":
						sample = uint64(7)
					case "id":
						sample = "42"
					case "str":
						sample = "Я +&猫"
					case "bool":
						sample = false
					default:
						t.Fatalf("unknown field %q", field)
					}
					if list, ok := sample.([]string); ok {
						expected[key] = list
					} else {
						expected.Set(key, fmt.Sprint(sample))
					}
					dest := opts.Field(i)
					if !strings.HasSuffix(kind, "!") {
						dest.Set(reflect.New(dest.Type().Elem()))
						dest = dest.Elem()
					}
					dest.Set(reflect.ValueOf(sample))
				}
				args = append(args, opts)
			}
			result := method.Call(args)
			if calls != 1 || !result[len(result)-1].IsNil() {
				t.Fatalf("calls=%d, err=%v", calls, result[len(result)-1].Interface())
			}
			if fields[4] != "empty" {
				data := result[0]
				if fields[4] == "list" {
					data = data.Index(0)
				}
				if data.Interface().(map[string]any)["id"] != "42" {
					t.Fatal("response lost")
				}
			}
			if _, ok := examples[fields[0]]; ok {
				typed := reflect.ValueOf(client).MethodByName(name + "Typed")
				if !typed.IsValid() {
					t.Fatalf("missing %sTyped", name)
				}
				values := typed.Call(args)
				if calls != 2 || !values[1].IsNil() {
					t.Fatalf("typed calls=%d, err=%v", calls, values[1].Interface())
				}
				item := values[0]
				if fields[4] == "list" {
					item = item.Index(0)
				}
				if item.Kind() != reflect.Struct || item.IsZero() {
					t.Fatal("missing typed response")
				}
			}

		})
	}
}

func TestQueryOmissionAndBucket(t *testing.T) {
	queries := []string{"", "with_member=false", "limit=0"}
	index := 0
	client := NewClient(Config{Token: "test"}, &http.Client{Transport: roundTripFunc(func(r *http.Request) (*http.Response, error) {
		if r.URL.RawQuery != queries[index] || r.URL.ForceQuery {
			t.Fatalf("unexpected URL: %s", r.URL)
		}
		index++
		return &http.Response{StatusCode: 200, Header: http.Header{}, Body: io.NopCloser(strings.NewReader("[]"))}, nil
	})})
	for _, opts := range []ListThreadMembersQuery{{}, {WithMember: QueryParam(false)}, {Limit: QueryParam(uint64(0))}} {
		if _, err := client.ListThreadMembers(context.Background(), "42", opts); err != nil {
			t.Fatal(err)
		}
	}
	if index != 3 || routeBucketKey("GET", "/guilds/42/bans") != routeBucketKey("GET", "/guilds/42/bans?after=3") {
		t.Fatal("query changed route bucket")
	}
}

func TestTypedResourceResponses(t *testing.T) {
	data, err := os.ReadFile("../tools/models.json")
	if err != nil {
		t.Fatal(err)
	}
	var models map[string]struct{ Example json.RawMessage }
	if err := json.Unmarshal(data, &models); err != nil {
		t.Fatal(err)
	}
	responses := map[string]string{
		"/api/v10/stage-instances/123":         string(models["StageInstance"].Example),
		"/api/v10/voice/regions":               "[" + string(models["VoiceRegion"].Example) + "]",
		"/api/v10/stickers/123456789012345680": string(models["Sticker"].Example),
		"/api/v10/applications/555/skus":       "[" + string(models["SKU"].Example) + "]",
		"/api/v10/soundboard-default-sounds":   "[" + string(models["SoundboardSound"].Example) + "]",
	}
	client := NewClient(Config{Token: "test"}, &http.Client{Transport: roundTripFunc(func(r *http.Request) (*http.Response, error) {
		body, ok := responses[r.URL.Path]
		if !ok || r.Method != "GET" {
			t.Fatalf("unexpected request %v", r)
		}
		return &http.Response{StatusCode: 200, Header: http.Header{}, Body: io.NopCloser(strings.NewReader(body))}, nil
	})})
	ctx := context.Background()
	stage, err := client.GetStageInstanceTyped(ctx, "123")
	if err != nil || stage.ID != "123456789012345678" || stage.GuildScheduledEventID != nil || stage.DiscoverableDisabled == nil || *stage.DiscoverableDisabled {
		t.Fatal(stage, err)
	}
	regions, err := client.ListVoiceRegionsTyped(ctx)
	if err != nil || len(regions) != 1 || !regions[0].Optimal {
		t.Fatal(regions, err)
	}
	sticker, err := client.GetStickerTyped(ctx, "123456789012345680")
	if err != nil || sticker.Type != 2 {
		t.Fatal(sticker, err)
	}
	skus, err := client.ListSkusTyped(ctx, "555")
	if err != nil || len(skus) != 1 || skus[0].Flags != 4 {
		t.Fatal(skus, err)
	}
	sounds, err := client.ListDefaultSoundboardSoundsTyped(ctx)
	if err != nil || len(sounds) != 1 || sounds[0].Volume != 0.75 || sounds[0].GuildID != nil {
		t.Fatal(sounds, err)
	}
}

func TestTypedQueryPreservesFalse(t *testing.T) {
	client := NewClient(Config{Token: "test"}, &http.Client{Transport: roundTripFunc(func(r *http.Request) (*http.Response, error) {
		if r.URL.RawQuery != "exclude_deleted=false&sku_ids=11%2C22" {
			t.Fatal(r.URL)
		}
		return &http.Response{StatusCode: 200, Header: http.Header{}, Body: io.NopCloser(strings.NewReader(`[{"id":"123456789012345681","deleted":false}]`))}, nil
	})})
	rows, err := client.ListEntitlementsTyped(context.Background(), "42", ListEntitlementsQuery{ExcludeDeleted: QueryParam(false), SKUIDs: QueryParam("11,22")})
	if err != nil || len(rows) != 1 || rows[0].ID != "123456789012345681" || rows[0].Deleted {
		t.Fatal(rows, err)
	}
}
