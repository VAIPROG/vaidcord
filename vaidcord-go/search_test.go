package vaidcord

import (
	"context"
	"errors"
	"testing"
)

func TestPendingIndex(t *testing.T) {
	calls := 0
	fetch := func() (map[string]any, error) {
		calls++
		return map[string]any{"documents_indexed": 0, "retry_after": 0.0}, nil
	}
	if _, err := waitForIndex(context.Background(), fetch); !errors.Is(err, ErrIndexPending) || calls != 4 {
		t.Fatalf("calls=%d err=%v", calls, err)
	}
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	_, err := waitForIndex(ctx, func() (map[string]any, error) {
		cancel()
		return map[string]any{"documents_indexed": 0, "retry_after": 9.0}, nil
	})
	if !errors.Is(err, context.Canceled) {
		t.Fatal(err)
	}
}
