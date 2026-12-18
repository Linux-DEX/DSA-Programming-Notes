// build_tags_and_modules.go
// Build constraints (tags) and Go modules.

//go:build linux || darwin

package main

import "fmt"

func main() {
	// Build tags: //go:build <expr> (new) or // +build (old).
	// Compile with: go build -tags=foo

	// Go modules: go.mod
	// module example.com/m
	// go 1.27
	// require github.com/foo/bar v1.2.3
	// replace github.com/foo/bar => ../bar
	// retract v1.0.0 // bad release

	// Workspaces: go.work with use directives.
	// Vendoring: go mod vendor; build uses vendor/ by default if present.
	// GOPROXY, GONOSUMDB, GONOSUMDB for private modules.
	// Internal packages: internal/ dirs restrict imports.

	fmt.Println("build tags select files at compile time.")
}
