// iterators.go
// Iterators: Go 1.23 range over func, iter package.

package main

import (
	"fmt"
	"iter"
	"slices"
)

func Count(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 0; i < n; i++ {
			if !yield(i) {
				return
			}
		}
	}
}

func main() {
	for v := range Count(5) {
		fmt.Print(v, " ")
	}
	fmt.Println()

	// iter.Seq2 for key/value.
	m := map[string]int{"a": 1, "b": 2}
	for k, v := range iterKeys(m) {
		fmt.Println(k, v)
	}

	// slices package helpers.
	s := []int{3, 1, 2}
	slices.Sort(s)
	fmt.Println(s)
	fmt.Println(slices.Contains(s, 2))
}

func iterKeys(m map[string]int) iter.Seq2[string, int] {
	return func(yield func(string, int) bool) {
		for k, v := range m {
			if !yield(k, v) {
				return
			}
		}
	}
}
