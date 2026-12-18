// memory_model.go
// Go memory model: happens-before, synchronization.

package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	// Channel send happens-before receive completes.
	ch := make(chan int)
	go func() { ch <- 42 }()
	v := <-ch
	fmt.Println("channel:", v)

	// Mutex: unlock happens-before subsequent lock.
	var mu sync.Mutex
	var data int
	go func() {
		mu.Lock()
		data = 7
		mu.Unlock()
	}()
	mu.Lock()
	fmt.Println("mutex data:", data)
	mu.Unlock()

	// Atomic operations synchronize.
	var x int64
	atomic.StoreInt64(&x, 9)
	fmt.Println("atomic:", atomic.LoadInt64(&x))

	// sync/atomic and sync provide happens-before; plain reads/writes need sync.
	fmt.Println("memory model defines happens-before rules.")
}
