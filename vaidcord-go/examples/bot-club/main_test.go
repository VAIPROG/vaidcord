package main

import (
	"os"
	"testing"
)

func TestExample(t *testing.T) {
	if os.Getenv("VAIDCORD_GO_COVER") == "" {
		t.Skip("requires the matching local fixture")
	}
	t.Chdir("../..")
	main()
}
