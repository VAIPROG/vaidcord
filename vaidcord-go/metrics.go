package vaidcord

import (
	"fmt"
	"strings"
	"sync"
	"time"
)

var limitsSeconds = [...]float64{0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, 30, 60, 120}

// RestMetrics collects bounded REST counters. Its zero value is ready for use.
type RestMetrics struct {
	mu       sync.Mutex
	statuses [600]uint64
	bins     [len(limitsSeconds) + 1]uint64
	retries  uint64
	seconds  float64
}

func (c *Client) WithMetrics(m *RestMetrics) *Client { clone := *c; clone.metrics = m; return &clone }

func (m *RestMetrics) attempt(status int, retry bool) {
	m.mu.Lock()
	defer m.mu.Unlock()
	if status < 100 || status > 599 {
		status = 0
	}
	m.statuses[status]++
	if retry {
		m.retries++
	}
}
func (m *RestMetrics) observe(d time.Duration) {
	m.mu.Lock()
	defer m.mu.Unlock()
	s := d.Seconds()
	m.seconds += s
	i := 0
	for i < len(limitsSeconds) && s > limitsSeconds[i] {
		i++
	}
	m.bins[i]++
}

// Prometheus returns a text exposition snapshot.
func (m *RestMetrics) Prometheus() string {
	m.mu.Lock()
	defer m.mu.Unlock()
	var b strings.Builder
	const name = "vaidcord_rest_duration_seconds"
	fmt.Fprintln(&b, "# TYPE", name, "histogram")
	var total uint64
	for i, n := range m.bins {
		total += n
		le := "+Inf"
		if i < len(limitsSeconds) {
			le = fmt.Sprint(limitsSeconds[i])
		}
		fmt.Fprintf(&b, "%s_bucket{sdk=\"go\",le=\"%s\"} %d\n", name, le, total)
	}
	fmt.Fprintf(&b, "%s_sum{sdk=\"go\"} %g\n%s_count{sdk=\"go\"} %d\n", name, m.seconds, name, total)
	fmt.Fprintf(&b, "# TYPE vaidcord_rest_retries_total counter\nvaidcord_rest_retries_total{sdk=\"go\"} %d\n", m.retries)
	fmt.Fprintln(&b, "# TYPE vaidcord_rest_attempts_total counter")
	for status, n := range m.statuses {
		if n == 0 {
			continue
		}
		label := fmt.Sprint(status)
		if status == 0 {
			label = "network"
		}
		fmt.Fprintf(&b, "vaidcord_rest_attempts_total{sdk=\"go\",status=\"%s\"} %d\n", label, n)
	}
	return b.String()
}
