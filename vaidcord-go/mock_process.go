package vaidcord

import (
	"bufio"
	"context"
	"errors"
	"io"
	"os/exec"
	"strings"
	"sync"
	"time"
)

// MockCordProcess owns a private child. Close it before starting another scenario.
type MockCordProcess struct {
	*MockCord
	cmd  *exec.Cmd
	once sync.Once
}

// StartMockCord runs binary (or mockcord on PATH) for the lifetime of ctx.
func StartMockCord(ctx context.Context, binary string) (*MockCordProcess, error) {
	if binary == "" {
		binary = "mockcord"
	}
	cmd := exec.CommandContext(ctx, binary)
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	if err = cmd.Start(); err != nil {
		return nil, err
	}
	proc := &MockCordProcess{MockCord: NewMockCord(), cmd: cmd}
	ready := make(chan bool, 1)
	go func() {
		reader := bufio.NewReader(stdout)
		line, err := reader.ReadString('\n')
		ready <- err == nil && strings.TrimSpace(line) == "MockCord http://127.0.0.1:18081"
		_, _ = io.Copy(io.Discard, reader)
	}()
	timer := time.NewTimer(10 * time.Second)
	defer timer.Stop()
	select {
	case ok := <-ready:
		if ok && ctx.Err() == nil {
			return proc, nil
		}
	case <-ctx.Done():
	case <-timer.C:
	}
	proc.Close()
	if ctx.Err() != nil {
		return nil, ctx.Err()
	}
	return nil, errors.New("MockCord failed to start. Check port 18081")
}

// Close kills and reaps only the process started by StartMockCord.
func (p *MockCordProcess) Close() {
	p.once.Do(func() { _ = p.cmd.Process.Kill(); _ = p.cmd.Wait() })
}
