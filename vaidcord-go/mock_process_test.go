package vaidcord

import (
	"context"
	"os"
	"testing"
)

func TestManagedMockCord(t *testing.T) {
	bin := os.Getenv("MOCKCORD_MANAGED_BIN")
	if bin == "" {
		t.Skip("set MOCKCORD_MANAGED_BIN")
	}
	ctx := context.Background()
	for range 2 {
		p, err := StartMockCord(ctx, bin)
		if err != nil {
			t.Fatal(err)
		}
		defer p.Close()
		if another, err := StartMockCord(ctx, bin); err == nil {
			another.Close()
			t.Fatal("occupied port accepted")
		}
		if _, err = p.InjectMessage(ctx, "123", "42", "owned"); err != nil {
			t.Fatal(err)
		}
		p.Close()
	}
}
