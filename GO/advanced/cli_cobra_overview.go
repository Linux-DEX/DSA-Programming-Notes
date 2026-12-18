// cli_cobra_overview.go
// CLI with flag (stdlib) and cobra overview.

package main

import (
	"flag"
	"fmt"
)

func main() {
	name := flag.String("name", "world", "name to greet")
	count := flag.Int("count", 1, "repeat count")
	flag.Parse()

	for i := 0; i < *count; i++ {
		fmt.Printf("hello %s\n", *name)
	}
	// Remaining args: flag.Args()
	fmt.Println("args:", flag.Args())

	// cobra (github.com/spf13/cobra) adds subcommands, completions, etc.
	fmt.Println("flag covers simple CLIs; cobra for complex ones.")
}
