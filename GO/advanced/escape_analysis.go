// escape_analysis.go
// Escape analysis: stack vs heap allocation.

package main

import "fmt"

func makeVal() *int {
	x := 42
	return &x // x escapes to heap
}

func noEscape(x int) int {
	return x + 1 // stays on stack
}

func main() {
	p := makeVal()
	fmt.Println(*p)
	fmt.Println(noEscape(5))

	// Inspect with: go build -gcflags="-m" .
	// Inlining: go build -gcflags="-m -m" .
	fmt.Println("escape analysis decides stack vs heap.")
}
