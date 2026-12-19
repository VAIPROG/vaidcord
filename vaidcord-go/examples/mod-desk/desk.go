package main

import (
	"fmt"
	"strconv"
	"strings"
)

type desk struct {
	next int
	open map[string]string
}

func (d *desk) reply(user, text string) string {
	cmd, arg, _ := strings.Cut(text, " ")
	if (cmd == "!close" || cmd == "!queue") && user != "77" {
		return "Staff only"
	}
	switch cmd {
	case "!queue":
		return fmt.Sprintf("Open: %d", len(d.open))
	case "!close":
		if _, ok := d.open[arg]; !ok {
			return "No such open case"
		}
		delete(d.open, arg)
		return "Closed #" + arg
	case "!report":
		if arg == "spam" || arg == "abuse" {
			for id, owner := range d.open {
				if owner == user {
					return "Already open #" + id
				}
			}
			d.next++
			id := strconv.Itoa(d.next)
			d.open[id] = user
			return fmt.Sprintf("Opened #%s (%s)", id, arg)
		}
	}
	return "Use !report spam or !report abuse"
}
