// sync_primitives.go
// sync: Mutex, RWMutex, WaitGroup, Once, Map, Pool, Cond, atomic.

package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	// sync.Map for concurrent map.
	var m sync.Map
	m.Store("a", 1)
	if v, ok := m.Load("a"); ok {
		fmt.Println("map:", v)
	}
	m.Range(func(k, v any) bool {
		fmt.Println("range:", k, v)
		return true
	})

	// sync.Pool.
	pool := sync.Pool{New: func() any { return make([]byte, 1024) }}
	b := pool.Get().([]byte)
	b[0] = 42
	pool.Put(b)

	// sync.Once.
	var once sync.Once
	for i := 0; i < 3; i++ {
		once.Do(func() { fmt.Println("once") })
	}

	// atomic.
	var counter int64
	atomic.AddInt64(&counter, 5)
	fmt.Println("atomic:", atomic.LoadInt64(&counter))

	// sync.Cond.
	var mu sync.Mutex
	cond := sync.NewCond(&mu)
	go func() {
		mu.Lock()
		defer mu.Unlock()
		cond.Signal()
	}()
	mu.Lock()
	cond.Wait()
	mu.Unlock()
	fmt.Println("cond signaled")
}
