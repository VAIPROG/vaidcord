package vaidcord

import (
	"context"
	"os"
	"testing"
)

// Run via mockcord/tests/socks.py.
func TestSocksREST(t *testing.T) {
	port := os.Getenv("VAIDCORD_TEST_SOCKS_PORT")
	if port == "" {
		t.Skip("no local proxy")
	}
	for _, tc := range [][2]string{{"socks4://", "127.0.0.1"}, {"socks5://test:pass@", "fixture.invalid"}} {
		c := NewClient(Config{Token: "local", ProxyURL: tc[0] + "127.0.0.1:" + port, BaseURL: "http://" + tc[1] + ":8080/api"}, nil)
		var res map[string]string
		if err := c.DoJSON(context.Background(), "GET", "/oauth2/applications/@me", nil, &res); err != nil || res["id"] != "42" {
			t.Fatal(res, err)
		}
	}
	c := NewClient(Config{Token: "local", ProxyURL: "socks4://127.0.0.1:" + port, BaseURL: "http://127.0.0.1:" + os.Getenv("VAIDCORD_TEST_BLOCKED") + "/api", MaxRetries: 1}, nil)
	if err := c.DoJSON(context.Background(), "GET", "/oauth2/applications/@me", nil, nil); err == nil {
		t.Fatal("rejected CONNECT succeeded")
	}
}
