package vaidcord

import (
	"context"
	"errors"
	"strings"
)

// MessageGuard applies only to MESSAGE_CREATE. Empty channels allow every channel.
type MessageGuard struct {
	Channels  []string
	Prefix    string
	AllowBots bool
}

func (g MessageGuard) Middleware() Middleware {
	allowed := make(map[string]bool)
	for _, id := range g.Channels {
		allowed[id] = true
	}
	return func(ctx context.Context, e Event, next Handler) error {
		if m := e.Message; e.Type == EventMessageCreate && m != nil {
			if (!g.AllowBots && m.Author.Bot) || (len(allowed) > 0 && !allowed[m.ChannelID]) || !strings.HasPrefix(m.Content, g.Prefix) {
				return nil
			}
		}
		return next(ctx, e)
	}
}

// Form binds ordered steps to an existing FSM storage key. Serialize calls per key.
type Form struct {
	session FSMContext
	name    string
	steps   []string
}

func (c FSMContext) Form(name string, steps ...string) (*Form, error) {
	seen := map[string]bool{}
	valid := func(v string) bool { return strings.TrimSpace(v) != "" && !strings.Contains(v, ":") }
	if !valid(name) || len(steps) == 0 {
		return nil, errors.New("invalid form")
	}
	for _, s := range steps {
		if !valid(s) || seen[s] {
			return nil, errors.New("invalid or duplicate step")
		}
		seen[s] = true
	}
	return &Form{c, name, append([]string(nil), steps...)}, nil
}

func (f *Form) position(ctx context.Context) (int, error) {
	state, err := f.session.GetState(ctx)
	if err != nil || state == "" {
		return -1, err
	}
	for i, s := range f.steps {
		if state == f.name+":"+s {
			return i, nil
		}
	}
	return -1, errors.New("state belongs to another form")
}

func (f *Form) move(ctx context.Context, i int) (string, error) {
	if i < 0 || i >= len(f.steps) {
		return "", nil
	}
	state := f.name + ":" + f.steps[i]
	if err := f.session.SetState(ctx, state); err != nil {
		return "", err
	}
	return state, nil
}
func (f *Form) Advance(ctx context.Context) (string, error) {
	i, err := f.position(ctx)
	if err != nil {
		return "", err
	}
	return f.move(ctx, i+1)
}
func (f *Form) Rewind(ctx context.Context) (string, error) {
	i, err := f.position(ctx)
	if err != nil {
		return "", err
	}
	return f.move(ctx, i-1)
}
func (f *Form) Capture(ctx context.Context, value any) (string, error) {
	i, err := f.position(ctx)
	if err != nil {
		return "", err
	}
	if i < 0 {
		return "", errors.New("start the form first")
	}
	if _, err = f.session.UpdateData(ctx, map[string]any{f.steps[i]: value}); err != nil {
		return "", err
	}
	return f.move(ctx, i+1)
}
func (f *Form) Finish(ctx context.Context) (map[string]any, error) {
	if _, err := f.position(ctx); err != nil {
		return nil, err
	}
	data, err := f.session.GetData(ctx)
	if err != nil {
		return nil, err
	}
	return data, f.session.Clear(ctx)
}
