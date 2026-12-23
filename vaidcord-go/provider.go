package vaidcord

import "context"

// DataKey identifies a typed dependency by identity, even when T is shared.
type DataKey[T any] struct{ unique byte }
type dataValue[T any] struct{ value T }

func NewDataKey[T any]() *DataKey[T] { return &DataKey[T]{} }

func (key *DataKey[T]) Get(ctx context.Context) (T, bool) {
	value, ok := ctx.Value(key).(dataValue[T])
	return value.value, ok
}

// Provide resolves the dependency once for the downstream chain.
func (key *DataKey[T]) Provide(resolve func(context.Context, Event) (T, error)) Middleware {
	return func(ctx context.Context, event Event, next Handler) error {
		value, err := resolve(ctx, event)
		if err != nil {
			return err
		}
		return next(context.WithValue(ctx, key, dataValue[T]{value}), event)
	}
}
