// errgroup_and_context.go
// errgroup and context: coordinated goroutines with cancellation.

package main

import (
	"context"
	"fmt"
	"sync"
	"time"
)

// A tiny errgroup-like helper using stdlib.
type group struct {
	cancel context.CancelFunc
	ctx    context.Context
	wg     sync.WaitGroup
	mu     sync.Mutex
	err    error
}

func newGroup(ctx context.Context) (*group, context.Context) {
	ctx, cancel := context.WithCancel(ctx)
	return &group{ctx: ctx, cancel: cancel}, ctx
}

func (g *group) Go(f func(context.Context) error) {
	g.wg.Add(1)
	go func() {
		defer g.wg.Done()
		if err := f(g.ctx); err != nil {
			g.mu.Lock()
			if g.err == nil {
				g.err = err
				g.cancel()
			}
			g.mu.Unlock()
		}
	}()
}

func (g *group) Wait() error {
	g.wg.Wait()
	g.cancel()
	return g.err
}

func main() {
	g, _ := newGroup(context.Background())
	for i := 0; i < 3; i++ {
		i := i
		g.Go(func(ctx context.Context) error {
			select {
			case <-time.After(100 * time.Millisecond):
				fmt.Println("done", i)
			case <-ctx.Done():
				return ctx.Err()
			}
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		fmt.Println("err:", err)
	}

	// Context with timeout.
	ctx2, cancel := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancel()
	select {
	case <-time.After(200 * time.Millisecond):
		fmt.Println("too slow")
	case <-ctx2.Done():
		fmt.Println("timeout:", ctx2.Err())
	}
}
