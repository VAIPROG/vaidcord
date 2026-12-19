package main

import (
	"fmt"
	"strings"
)

type club struct {
	scores map[string]int
	loans  map[string]string
	votes  map[string]string
	tasks  map[string][]string
}

func newClub() *club {
	return &club{scores: make(map[string]int), loans: make(map[string]string), votes: make(map[string]string), tasks: make(map[string][]string)}
}

func (c *club) reply(user, text string) string {
	cmd, arg, _ := strings.Cut(text, " ")
	switch cmd {
	case "!echo":
		if arg != "" {
			return arg
		}
	case "!play":
		switch arg {
		case "reset":
			c.scores[user] = 0
		case "":
			c.scores[user]++
		default:
			return "Use !play or !play reset"
		}
		return fmt.Sprintf("Score: %d", c.scores[user])
	case "!book":
		return c.book(user, arg)
	case "!pizza":
		if arg != "mushroom" && arg != "olive" {
			return "Use !pizza mushroom or !pizza olive"
		}
		c.votes[user] = arg
		olives := 0
		for _, v := range c.votes {
			if v == "olive" {
				olives++
			}
		}
		return fmt.Sprintf("Mushroom %d • Olive %d", len(c.votes)-olives, olives)
	case "!todo":
		queue := c.tasks[user]
		if task, ok := strings.CutPrefix(arg, "add "); ok && strings.TrimSpace(task) != "" {
			queue = append(queue, task)
		} else if arg == "done" {
			if len(queue) > 0 {
				queue = queue[1:]
			}
		} else {
			return "Use !todo add TASK or !todo done"
		}
		c.tasks[user] = queue
		if len(queue) == 0 {
			return "All done!"
		}
		return "Next: " + queue[0]
	case "!help":
		return suggest(arg)
	}
	return "Try !echo, !play, !book, !pizza, !todo or !help"
}
func (c *club) book(user, arg string) string {
	action, title, _ := strings.Cut(arg, " ")
	switch {
	case action == "borrow" && strings.TrimSpace(title) != "":
		if _, taken := c.loans[title]; taken {
			return "Already checked out"
		}
		c.loans[title] = user
		return "Enjoy " + title
	case action == "return":
		if c.loans[title] != user {
			return "Not your loan"
		}
		delete(c.loans, title)
		return "Returned"
	}
	return "Use !book borrow TITLE or !book return TITLE"
}

// Match one adjacent swap in a short ASCII command.
func suggest(word string) string {
	for _, candidate := range []string{"join", "leave", "count"} {
		if word == candidate {
			return "Try !" + candidate
		}
		if len(word) != len(candidate) {
			continue
		}
		for i := 1; i < len(word); i++ {
			letters := []byte(word)
			letters[i-1], letters[i] = letters[i], letters[i-1]
			if string(letters) == candidate {
				return "Try !" + candidate
			}
		}
	}
	return "Try !join, !leave or !count"
}
