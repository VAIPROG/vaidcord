//go:build !windows

package vaidcord

import (
	"bytes"
	"strings"
	"testing"
)

func TestWorkerLifecycle(t *testing.T) {
	var output bytes.Buffer
	r := Radio{Binary: "../mockcord/tests/radio-worker.sh", Log: &output}
	ctx := t.Context()
	t.Setenv("DISCORD_BOT_TOKEN", "never-pass-this")
	if err := r.Play(ctx, strings.NewReader("samples")); err != nil || output.String() != "samples" {
		t.Fatal(err, output.String())
	}
	output.Reset()
	if err := r.Listen(ctx, "42", &output); err != nil || output.String() != "abcd" {
		t.Fatal(err, output.String())
	}
	if r.Listen(ctx, "0", &output) == nil || r.Listen(ctx, "42", nil) == nil {
		t.Fatal("invalid listener")
	}
	r.Token = "local"
	if r.Play(ctx, nil) == nil {
		t.Fatal("token without targets")
	}
	r.Targets = map[string]string{"1": "-1"}
	if r.Play(ctx, nil) == nil {
		t.Fatal("invalid target")
	}
	r.Targets = map[string]string{"1": "2", "3": "4"}
	if r.Listen(ctx, "42", &output) == nil {
		t.Fatal("multiple rooms for listen")
	}
	if r.Play(ctx, nil) == nil {
		t.Fatal("offline worker accepted live request")
	}
}
