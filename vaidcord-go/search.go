package vaidcord

import (
	"context"
	"errors"
	"iter"
	"math"
	"time"
)

// ErrIndexPending means Discord needs more than three retries or ten seconds of waiting.
var ErrIndexPending = errors.New("Discord search index is still pending")

func waitForIndex(ctx context.Context, fetch func() (map[string]any, error)) (map[string]any, error) {
	remaining := 10.0
	for attempt := 0; attempt < 4; attempt++ {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		page, err := fetch()
		if err != nil {
			return nil, err
		}
		_, indexed := page["documents_indexed"]
		raw, pending := page["retry_after"]
		if !indexed || !pending {
			return page, nil
		}
		delay, ok := raw.(float64)
		if !ok || delay < 0 || math.Trunc(delay) != delay {
			return nil, errors.New("invalid search retry_after")
		}
		if attempt == 3 || delay > remaining {
			break
		}
		remaining -= delay
		select {
		case <-ctx.Done():
			return nil, ctx.Err()
		case <-time.After(time.Duration(delay) * time.Second):
		}
	}
	return nil, ErrIndexPending
}

func (c *Client) SearchGuildMessagesReady(ctx context.Context, guildID string, opts SearchGuildMessagesQuery) (map[string]any, error) {
	return waitForIndex(ctx, func() (map[string]any, error) { return c.SearchGuildMessages(ctx, guildID, opts) })
}

func (c *Client) SearchThreadsReady(ctx context.Context, channelID string, opts SearchThreadsQuery) (map[string]any, error) {
	return waitForIndex(ctx, func() (map[string]any, error) { return c.SearchThreads(ctx, channelID, opts) })
}

// IterSearchHits streams matching messages only. Limit is the total number of
// unique hits (default 100), not the per-request page size.
func (c *Client) IterSearchHits(ctx context.Context, guild string, query SearchGuildMessagesQuery) iter.Seq2[map[string]any, error] {
	return func(yield func(map[string]any, error) bool) {
		opts := query
		limit, offset := uint64(100), uint64(0)
		if opts.Limit != nil {
			limit = *opts.Limit
		}
		if opts.Offset != nil {
			offset = *opts.Offset
		}
		if offset > 9975 {
			yield(nil, errors.New("invalid search offset"))
			return
		}
		seen := map[string]bool{}
		for uint64(len(seen)) < limit && offset <= 9975 {
			opts.Offset = QueryParam(offset)
			opts.Limit = QueryParam(min(uint64(25), limit-uint64(len(seen))))
			page, err := c.SearchGuildMessagesReady(ctx, guild, opts)
			if err != nil {
				yield(nil, err)
				return
			}
			groups, ok := page["messages"].([]any)
			total, valid := page["total_results"].(float64)
			if !ok || !valid {
				yield(nil, errors.New("invalid search page"))
				return
			}
			if len(groups) == 0 {
				return
			}
			for _, raw := range groups {
				group, ok := raw.([]any)
				if !ok {
					yield(nil, errors.New("invalid search result group"))
					return
				}
				for _, item := range group {
					msg, _ := item.(map[string]any)
					if msg["hit"] != true {
						continue
					}
					id, _ := msg["id"].(string)
					if id == "" {
						yield(nil, errors.New("search hit missing ID"))
						return
					}
					if seen[id] {
						continue
					}
					seen[id] = true
					if !yield(msg, nil) || uint64(len(seen)) == limit {
						return
					}
				}
			}
			offset += uint64(len(groups))
			if float64(offset) >= total {
				return
			}
		}
	}
}
