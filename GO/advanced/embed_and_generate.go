// embed_and_generate.go
// go:embed and go:generate.

package main

import (
	"embed"
	"fmt"
)

//go:embed hello.txt
var content string

//go:embed assets
var assets embed.FS

func main() {
	fmt.Println("embedded string:", content)
	entries, _ := assets.ReadDir("assets")
	for _, e := range entries {
		fmt.Println("asset:", e.Name())
	}

	// go:generate directives run code generation:
	// //go:generate stringer -type=Status
	// //go:generate mockgen -source=foo.go -destination=mock_foo.go
	fmt.Println("go:embed and go:generate automate assets and codegen.")
}
