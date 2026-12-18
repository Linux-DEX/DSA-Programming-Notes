// profiling_pprof.go
// Profiling with pprof and benchmarks.

package main

import (
	"fmt"
	"os"
	"runtime/pprof"
	"time"
)

func work() {
	s := 0
	for i := 0; i < 1e7; i++ {
		s += i
	}
	_ = s
}

func main() {
	f, _ := os.Create("/tmp/scratchpad/cpu.prof")
	defer f.Close()
	pprof.StartCPUProfile(f)
	defer pprof.StopCPUProfile()

	work()
	time.Sleep(10 * time.Millisecond)
	fmt.Println("profile written")

	// Heap profile: pprof.WriteHeapProfile(f)
	// HTTP: import _ "net/http/pprof" then visit /debug/pprof/
	// Benchmarks: go test -bench=. -benchmem
	// Trace: go test -trace=trace.out; go tool trace
}
