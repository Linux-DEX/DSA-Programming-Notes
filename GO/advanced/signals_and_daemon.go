// signals_and_daemon.go
// Signals and graceful lifecycle.

package main

import (
	"context"
	"fmt"
	"os"
	"os/signal"
	"syscall"
	"time"
)

func main() {
	sigs := make(chan os.Signal, 1)
	signal.Notify(sigs, syscall.SIGINT, syscall.SIGTERM)

	go func() {
		time.Sleep(100 * time.Millisecond)
		// simulate signal for demo
		sigs <- syscall.SIGTERM
	}()

	sig := <-sigs
	fmt.Println("got signal:", sig)

	// Common pattern: signal.NotifyContext (Go 1.16+).
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	_ = ctx
	stop()
	fmt.Println("done")
}
