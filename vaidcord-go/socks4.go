package vaidcord

import (
	"context"
	"errors"
	"io"
	"net"
	"strconv"
	"strings"
	"time"
)

// SOCKS4 CONNECT uses a locally resolved IPv4 address and an empty USERID.
func socks4Dialer(proxy string, remote bool) func(context.Context, string, string) (net.Conn, error) {
	return func(ctx context.Context, _ string, target string) (net.Conn, error) {
		ctx, cancel := context.WithTimeout(ctx, 10*time.Second)
		defer cancel()
		host, service, err := net.SplitHostPort(target)
		if err != nil {
			return nil, err
		}
		port, err := strconv.ParseUint(service, 10, 16)
		if err != nil {
			return nil, err
		}
		req := []byte{4, 1, byte(port >> 8), byte(port), 0, 0, 0, 1, 0}
		if remote && net.ParseIP(host) == nil {
			if len(host) > 255 || strings.ContainsRune(host, 0) {
				return nil, errors.New("invalid SOCKS4a hostname")
			}
			req = append(append(req, host...), 0)
		} else {
			ips, err := net.DefaultResolver.LookupIP(ctx, "ip4", host)
			if err != nil || len(ips) == 0 {
				return nil, errors.New("SOCKS4 requires IPv4")
			}
			copy(req[4:8], ips[0].To4())
		}
		conn, err := (&net.Dialer{}).DialContext(ctx, "tcp", proxy)
		if err != nil {
			return nil, err
		}
		stop := context.AfterFunc(ctx, func() { conn.Close() })
		defer stop()
		deadline, _ := ctx.Deadline()
		conn.SetDeadline(deadline)

		var reply [8]byte
		if _, err = conn.Write(req); err == nil {
			_, err = io.ReadFull(conn, reply[:])
		}
		if err != nil || reply[0] != 0 || reply[1] != 90 || !stop() {
			conn.Close()
			return nil, errors.New("SOCKS4 connection failed")
		}
		conn.SetDeadline(time.Time{})
		return conn, nil
	}
}
