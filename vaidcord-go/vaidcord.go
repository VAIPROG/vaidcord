// Package vaidcord provides a Discord bot SDK for Go. It includes a REST
// client, Gateway events, command routing, middleware and local testing
// with MockCord. Voice playback and reception use the VaidCord radio worker.
package vaidcord

const (
	LibraryName = "vaidcord-go"
	Version     = "1.0.1"
	UserAgent   = "DiscordBot (https://github.com/VAIPROG/vaidcord, " + Version + ") " + LibraryName + "/" + Version
)
