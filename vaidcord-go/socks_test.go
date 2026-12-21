package vaidcord

import (
	"context"
	"os"
	"strconv"
	"testing"
)

// Run via mockcord/tests/socks.py.
func TestSocksREST(t *testing.T) {
	port := os.Getenv("VAIDCORD_TEST_SOCKS_PORT")
	if port == "" {
		t.Skip("no local proxy")
	}
	for _, tc := range [][2]string{{"socks4://", "127.0.0.1"}, {"socks4a://", "fixture.invalid"}, {"socks5", "fixture.invalid"}} {
		endpoint := tc[0] + "127.0.0.1:" + port
		if tc[0] == "socks5" {
			n, _ := strconv.Atoi(port)
			var err error
			endpoint, err = SOCKS5Proxy("127.0.0.1", uint16(n), "test", "p@:/")
			if err != nil {
				t.Fatal(err)
			}
		}
		c := NewClient(Config{Token: "local", ProxyURL: endpoint, BaseURL: "http://" + tc[1] + ":8080/api"}, nil)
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

func TestNativeTransport(t *testing.T) {
	url := os.Getenv("VAIDCORD_TEST_ENCRYPTED")
	if url == "" {
		t.Skip("no encrypted fixture")
	}
	net, err := OpenNetwork(context.Background(), NetworkOptions{Shadowsocks: url, Hosts: map[string]string{"fixture.example.net": "192.0.2.55"}})
	if err != nil {
		t.Fatal(err)
	}
	defer net.Close()
	c := NewClient(Config{Token: "local", ProxyURL: net.ProxyURL, BaseURL: "http://fixture.example.net:8080/api"}, nil)
	var res map[string]string
	if err := c.DoJSON(context.Background(), "GET", "/oauth2/applications/@me", nil, &res); err != nil || res["id"] != "55" {
		t.Fatal(res, err)
	}
}
