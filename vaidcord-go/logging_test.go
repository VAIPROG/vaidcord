package vaidcord

import (
	"strings"
	"testing"
)

func TestLogLevels(t *testing.T) {
	var got []LogEvent
	l := NewLogger("voice", LogConfig{Sink: func(e LogEvent) { got = append(got, e) }, Styles: map[LogLevel]LogStyle{LogErr: {15, 196}}})
	var g Gateway
	WithGatewayLogger(l)(&g)
	g.logger.Debug("test")
	g.logger.Info("test")
	g.logger.Success("test")
	g.logger.Retrying("test")
	g.logger.Warn("test")
	g.logger.Err("test")
	g.logger.Failed("test")
	g.logger.Crash("test")
	if len(got) != 7 || got[0] != (LogEvent{LogInfo, "voice", "test", ""}) {
		t.Fatal(got)
	}
	if !strings.Contains(got[4].Trace, "APP logging_test.go:") {
		t.Fatal(got[4])
	}
	if l.Format(LogErr, "test", false) != "[ERR     ] [voice                   ] test" || !strings.Contains(l.Format(LogErr, "test", true), "38;5;15;48;5;196mERR     \x1b[0m") {
		t.Fatal("style")
	}
	if !strings.Contains(l.Format(LogInfo, "test", true), "48;5;24m") {
		t.Fatal("default")
	}
	NewLogger("test", LogConfig{NoColor: true}).Info("plain")
}
