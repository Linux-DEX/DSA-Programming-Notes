// testing_advanced.go
// Advanced testing: table-driven, subtests, parallel, benchmarks, fuzz.

package main

import (
	"fmt"
	"testing"
)

func Add(a, b int) int { return a + b }

func TestAdd(t *testing.T) {
	cases := []struct {
		name string
		a, b int
		want int
	}{
		{"pos", 2, 3, 5},
		{"neg", -1, 1, 0},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := Add(c.a, c.b); got != c.want {
				t.Errorf("got %d want %d", got, c.want)
			}
		})
	}
}

func BenchmarkAdd(b *testing.B) {
	for i := 0; i < b.N; i++ {
		Add(2, 3)
	}
}

func FuzzAdd(f *testing.F) {
	f.Add(2, 3)
	f.Fuzz(func(t *testing.T, a, b int) {
		_ = Add(a, b)
	})
}

func main() {
	fmt.Println("run: go test -v -bench=. -fuzz=Fuzz ./...")
}
