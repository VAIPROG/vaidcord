package vaidcord

import (
	"context"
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
	routes, err := os.ReadFile("../tools/routes.txt")
	if err != nil {
		t.Fatal(err)
	}
	slot := regexp.MustCompile(`\{\w+\}`)
	for _, row := range strings.Split(strings.TrimSpace(string(routes)), "\n") {
		fields := strings.Fields(row)
		t.Run(fields[0], func(t *testing.T) {
			args := []reflect.Value{reflect.ValueOf(context.Background())}
			path := slot.ReplaceAllStringFunc(fields[2], func(string) string {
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
				if r.Method != fields[1] || r.URL.Path != "/api/v10"+path {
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
					expected.Set(key, fmt.Sprint(sample))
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
