// concurrency_patterns.go
// Concurrency patterns: worker pool, fan-in/fan-out, pipeline, done channel.

package main

import (
	"fmt"
	"sync"
)

func worker(id int, jobs <-chan int, results chan<- int) {
	for j := range jobs {
		results <- j * 2
	}
}

func main() {
	// Worker pool.
	jobs := make(chan int, 10)
	results := make(chan int, 10)
	for w := 1; w <= 3; w++ {
		go worker(w, jobs, results)
	}
	for j := 1; j <= 5; j++ {
		jobs <- j
	}
	close(jobs)
	for a := 1; a <= 5; a++ {
		fmt.Println(<-results)
	}

	// Fan-out: multiple goroutines read from one channel.
	// Fan-in: multiple channels merged into one.
	in1, in2 := make(chan int), make(chan int)
	out := make(chan int)
	var wg sync.WaitGroup
	merge := func(c <-chan int) {
		for v := range c {
			out <- v
		}
		wg.Done()
	}
	wg.Add(2)
	go merge(in1)
	go merge(in2)
	go func() { wg.Wait(); close(out) }()
	go func() { in1 <- 1; in1 <- 2; close(in1) }()
	go func() { in2 <- 3; close(in2) }()
	for v := range out {
		fmt.Println("merged:", v)
	}

	// Done channel for cancellation.
	done := make(chan struct{})
	go func() {
		for {
			select {
			case <-done:
				fmt.Println("stopped")
				return
			default:
			}
		}
	}()
	close(done)
}
