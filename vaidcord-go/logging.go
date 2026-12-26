package vaidcord

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

type LogLevel string

const (
	LogDebug    LogLevel = "DEBUG"
	LogInfo     LogLevel = "INFO"
	LogSuccess  LogLevel = "SUCCESS"
	LogRetrying LogLevel = "RETRYING"
	LogWarn     LogLevel = "WARN"
	LogErr      LogLevel = "ERR"
	LogFailed   LogLevel = "FAILED"
	LogCrash    LogLevel = "CRASH"
)

type LogStyle struct{ FG, BG uint8 }
type LogEvent struct {
	Level           LogLevel
	Module, Message string
	Trace           string
}

// Sink receives unformatted events instead of stderr. It must be safe for concurrent use.
type LogConfig struct {
	Level   LogLevel
	NoColor bool
	Styles  map[LogLevel]LogStyle
	Sink    func(LogEvent)
}

var logRanks = map[LogLevel]int{LogDebug: 10, LogInfo: 20, LogSuccess: 25, LogRetrying: 30, LogWarn: 30, LogErr: 40, LogFailed: 40, LogCrash: 50}
var backgrounds = map[LogLevel]uint8{LogDebug: 238, LogInfo: 24, LogSuccess: 22, LogRetrying: 60, LogWarn: 94, LogErr: 124, LogFailed: 88, LogCrash: 52}

type Logger struct {
	module string
	config LogConfig
	color  bool
}

func NewLogger(module string, config LogConfig) *Logger {
	if config.Level == "" {
		config.Level = LogInfo
	}
	styles := make(map[LogLevel]LogStyle, len(config.Styles))
	for k, v := range config.Styles {
		styles[k] = v
	}
	config.Styles = styles
	stat, err := os.Stderr.Stat()
	color := !config.NoColor && err == nil && stat.Mode()&os.ModeCharDevice != 0 && os.Getenv("TERM") != "dumb" && os.Getenv("NO_COLOR") == ""
	return &Logger{module, config, color}
}

func (l *Logger) Format(level LogLevel, message string, color bool) string {
	badge := fmt.Sprintf("%-8s", level)
	if color {
		style, ok := l.config.Styles[level]
		if !ok {
			style = LogStyle{15, backgrounds[level]}
		}
		badge = fmt.Sprintf("\x1b[1;38;5;%d;48;5;%dm%s\x1b[0m", style.FG, style.BG, badge)
	}
	module := l.module
	if chars := []rune(module); len(chars) > 24 {
		module = "…" + string(chars[len(chars)-23:])
	}
	return fmt.Sprintf("[%s] [%-24s] %s", badge, module, message)
}

func logTrace() string {
	var pcs [20]uintptr
	n := runtime.Callers(3, pcs[:])
	frames := runtime.CallersFrames(pcs[:n])
	var trace string
	var app, sdk bool
	for {
		frame, more := frames.Next()
		fn := frame.Function
		const prefix = "github.com/VAIPROG/vaidcord/vaidcord-go."
		internal := strings.HasPrefix(fn, prefix) && !strings.HasSuffix(frame.File, "_test.go")
		if strings.HasPrefix(fn, "runtime.") || strings.HasPrefix(fn, "testing.") {
			break
		}
		if !strings.HasPrefix(fn, prefix+"(*Logger).") && ((internal && !sdk) || (!internal && !app)) {
			origin := "APP"
			if internal {
				origin = "SDK"
				sdk = true
			} else {
				app = true
			}
			trace += fmt.Sprintf("\n    at %s %s:%d %s", origin, filepath.Base(frame.File), frame.Line, filepath.Base(fn))
		}
		if !more || (app && sdk) {
			break
		}
	}
	return trace
}

func (l *Logger) Log(level LogLevel, message string) {
	if l == nil || logRanks[level] < logRanks[l.config.Level] {
		return
	}
	trace := ""
	if logRanks[level] >= 40 {
		trace = logTrace()
	}
	if l.config.Sink != nil {
		l.config.Sink(LogEvent{level, l.module, message, trace})
		return
	}
	fmt.Fprintln(os.Stderr, l.Format(level, message, l.color)+trace)
}
func (l *Logger) Debug(message string)    { l.Log(LogDebug, message) }
func (l *Logger) Info(message string)     { l.Log(LogInfo, message) }
func (l *Logger) Success(message string)  { l.Log(LogSuccess, message) }
func (l *Logger) Retrying(message string) { l.Log(LogRetrying, message) }
func (l *Logger) Warn(message string)     { l.Log(LogWarn, message) }
func (l *Logger) Err(message string)      { l.Log(LogErr, message) }
func (l *Logger) Failed(message string)   { l.Log(LogFailed, message) }
func (l *Logger) Crash(message string)    { l.Log(LogCrash, message) }

func WithGatewayLogger(logger *Logger) GatewayOption {
	return func(g *Gateway) { g.logger = logger }
}

// WithBotLogger attaches a logger to the bot's gateway.
func WithBotLogger(logger *Logger) BotOption {
	return func(bot *Bot) { bot.logger = logger }
}
