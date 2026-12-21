package vaidcord

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"io"
	"net"
	"net/url"
	"os/exec"
	"strconv"
	"strings"
)

// NetworkOptions configures one private vaidcord-transport process.
type NetworkOptions struct {
	Shadowsocks string            `json:"shadowsocks,omitempty"`
	DNS         string            `json:"dns,omitempty"`
	Hosts       map[string]string `json:"hosts,omitempty"`
	Binary      string            `json:"-"`
}

type Network struct {
	ProxyURL string
	cmd      *exec.Cmd
	input    io.WriteCloser
}

// OpenNetwork passes the configuration over stdin. Close the network after the last request.
func OpenNetwork(ctx context.Context, options NetworkOptions) (*Network, error) {
	binary := options.Binary
	if binary == "" {
		binary = "vaidcord-transport"
	}
	cmd := exec.CommandContext(ctx, binary)
	in, err := cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	out, err := cmd.StdoutPipe()
	if err != nil {
		in.Close()
		return nil, err
	}
	if err = cmd.Start(); err != nil {
		return nil, err
	}
	n := &Network{input: in, cmd: cmd}
	if err = json.NewEncoder(in).Encode(options); err != nil {
		n.Close()
		return nil, err
	}
	url, err := bufio.NewReader(out).ReadString('\n')
	if err != nil || !strings.HasPrefix(url, "socks5://via:") {
		n.Close()
		return nil, errors.New("VaidCord transport failed to start")
	}
	n.ProxyURL = strings.TrimSpace(url)
	return n, nil
}

func (n *Network) Close() error {
	n.input.Close()
	return n.cmd.Wait()
}

// SOCKS5Proxy encodes raw credentials. Treat the returned URL as a secret.
func SOCKS5Proxy(host string, port uint16, username, password string) (string, error) {
	if host == "" || strings.ContainsAny(host, "/@?#") || port == 0 || len(username) == 0 || len(username) > 255 || len(password) == 0 || len(password) > 255 {
		return "", errors.New("invalid SOCKS5 address or credentials")
	}
	u := url.URL{Scheme: "socks5", Host: net.JoinHostPort(host, strconv.Itoa(int(port))), User: url.UserPassword(username, password)}
	return u.String(), nil
}
