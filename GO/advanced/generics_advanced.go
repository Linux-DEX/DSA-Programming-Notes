// generics_advanced.go
// Generics advanced: constraints, type sets, type inference.

package main

import "fmt"

// Use own constraint to avoid external dep.
type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](vals []T) T {
	var s T
	for _, v := range vals {
		s += v
	}
	return s
}

// Type set with methods.
type Stringer interface {
	String() string
}

func PrintAll[T Stringer](items []T) {
	for _, it := range items {
		fmt.Println(it.String())
	}
}

type MyInt int

func (m MyInt) String() string { return fmt.Sprintf("MyInt(%d)", m) }

func main() {
	fmt.Println(Sum([]int{1, 2, 3}))
	fmt.Println(Sum([]float64{1.5, 2.5}))
	PrintAll([]MyInt{1, 2})

	// The standard library and golang.org/x/exp offer reusable constraints.
}
