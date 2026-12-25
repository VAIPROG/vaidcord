package vaidcord

import (
	"strconv"
	"strings"
)

var markdownEscaper = strings.NewReplacer(
	"\\", "\\\\",
	"*", "\\*",
	"_", "\\_",
	"`", "\\`",
	"~", "\\~",
	"|", "\\|",
	">", "\\>",
)

func EscapeMarkdown(text string) string {
	return markdownEscaper.Replace(text)
}

func Bold(text string) string {
	return "**" + text + "**"
}

func Italic(text string) string {
	return "*" + text + "*"
}

func InlineCode(text string) string {
	return "`" + strings.ReplaceAll(text, "`", "\\`") + "`"
}

func CodeBlock(code string, language string) string {
	if language != "" {
		return "```" + language + "\n" + strings.ReplaceAll(code, "```", "\\`\\`\\`") + "\n```"
	}
	return "```\n" + strings.ReplaceAll(code, "```", "\\`\\`\\`") + "\n```"
}

func MentionUser(userID string) string {
	return "<@" + userID + ">"
}

func MentionChannel(channelID string) string {
	return "<#" + channelID + ">"
}

func MentionRole(roleID string) string {
	return "<@&" + roleID + ">"
}

func Underline(text string) string      { return "__" + text + "__" }
func Strikethrough(text string) string  { return "~~" + text + "~~" }
func Spoiler(text string) string        { return "||" + text + "||" }
func Quote(text string) string          { return "> " + strings.ReplaceAll(text, "\n", "\n> ") }
func RelativeTime(seconds int64) string { return "<t:" + strconv.FormatInt(seconds, 10) + ":R>" }
func MessageLink(guild, channel, message string) string {
	return "https://discord.com/channels/" + guild + "/" + channel + "/" + message
}

// SnowflakeTimeMS returns Unix milliseconds, not Discord timestamp seconds.
func SnowflakeTimeMS(id uint64) int64 { return int64(id>>22) + 1420070400000 }

func Heading(text string) string {
	return "# " + text
}

func Subheading(text string) string {
	return "## " + text
}

func Subtext(text string) string {
	return "-# " + text
}

func Bullets(items ...string) string {
	lines := make([]string, len(items))
	for i, item := range items {
		lines[i] = "- " + item
	}
	return strings.Join(lines, "\n")
}

func Numbered(items ...string) string {
	lines := make([]string, len(items))
	for i, item := range items {
		lines[i] = strconv.Itoa(i+1) + ". " + item
	}
	return strings.Join(lines, "\n")
}
