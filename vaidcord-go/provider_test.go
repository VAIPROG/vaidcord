package vaidcord

import (
	"context"
	"errors"
	"testing"
)

func TestProviderScope(t *testing.T) {
	key, other := NewDataKey[string](), NewDataKey[string]()
	ctx := context.Background()
	layer := key.Provide(func(context.Context, Event) (string, error) { return "staff", nil })
	called := false
	err := layer(ctx, Event{}, func(inner context.Context, _ Event) error {
		called = true
		if v, ok := key.Get(inner); !ok || v != "staff" {
			t.Fatal("missing data")
		}
		if _, ok := other.Get(inner); ok {
			t.Fatal("colliding keys")
		}
		return nil
	})
	if !called || err != nil {
		t.Fatal("handler not called")
	}
	if _, ok := key.Get(ctx); ok {
		t.Fatal("escaped scope")
	}
	failure := errors.New("offline")
	layer = key.Provide(func(context.Context, Event) (string, error) { return "", failure })
	if layer(ctx, Event{}, nil) != failure {
		t.Fatal("lost resolver error")
	}
}

func BenchmarkProvide(b *testing.B) {
	key := NewDataKey[int]()
	layer := key.Provide(func(context.Context, Event) (int, error) { return 42, nil })
	end := func(ctx context.Context, _ Event) error {
		if v, ok := key.Get(ctx); !ok || v != 42 {
			b.Fatal("missing value")
		}
		return nil
	}
	ctx := context.Background()
	for b.Loop() {
		if err := layer(ctx, Event{}, end); err != nil {
			b.Fatal(err)
		}
	}
}
