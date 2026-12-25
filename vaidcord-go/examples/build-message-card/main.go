// Compare stdout with tools/message-card.txt before changing shared formatting.
package main

import (
	"fmt"
	"strconv"

	vc "github.com/VAIPROG/vaidcord/vaidcord-go"
)

func main() {
	const mid = 175928847299117063
	fmt.Println(vc.Underline("Sound check"), vc.Spoiler("Track 02"))
	fmt.Println(vc.Quote("Joined\nPlaying"))
	fmt.Println(vc.Strikethrough("Queued"), vc.RelativeTime(vc.SnowflakeTimeMS(mid)/1000))
	fmt.Println(vc.MessageLink("10", "20", strconv.FormatUint(mid, 10)))
}
