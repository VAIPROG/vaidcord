package vaidcord

import "testing"

func TestMessageBlocks(t *testing.T) {
	if got := Heading("A"); got != "# A" {
		t.Errorf("Heading: %q", got)
	}
	if got := Subheading("A"); got != "## A" {
		t.Errorf("Subheading: %q", got)
	}
	if got := Subtext("A"); got != "-# A" {
		t.Errorf("Subtext: %q", got)
	}
	if got := Bullets("A", "B"); got != "- A\n- B" {
		t.Errorf("Bullets: %q", got)
	}
	if got := Numbered("A", "B"); got != "1. A\n2. B" {
		t.Errorf("Numbered: %q", got)
	}
}
