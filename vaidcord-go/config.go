package vaidcord

import (
	"fmt"
	"strings"
)

type Config struct {
	Token      string
	APIVersion string
	BaseURL    string
	ProxyURL   string
	// MaxRetries bounds retries after 429/5xx/network failures (default 3).
	MaxRetries int
}

func (c Config) WithDefaults() Config {
	if c.APIVersion == "" {
		c.APIVersion = "10"
	}
	if c.BaseURL == "" {
		c.BaseURL = "https://discord.com/api"
	}
	if c.MaxRetries <= 0 {
		c.MaxRetries = 3
	}
	return c
}

// ConfigForMode selects the REST target and keeps live credentials out of MockCord.
func ConfigForMode(mode, token string) (Config, error) {
	switch mode {
	case "MOCK":
		return Config{Token: "local", BaseURL: "http://127.0.0.1:18081/api"}.WithDefaults(), nil
	case "PROD":
		if strings.TrimSpace(token) != "" {
			return Config{Token: token}.WithDefaults(), nil
		}
	}
	return Config{}, fmt.Errorf("expected MOCK or PROD with a token")
}

// String omits credentials and URLs, which can include passwords.
func (c Config) String() string {
	return fmt.Sprintf("Config{APIVersion:%q MaxRetries:%d Proxy:%t}", c.APIVersion, c.MaxRetries, c.ProxyURL != "")
}
func (c Config) GoString() string  { return c.String() }
func (c *Client) String() string   { return "Client{" + c.config.String() + "}" }
func (c *Client) GoString() string { return c.String() }
