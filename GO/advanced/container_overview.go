// container_overview.go
// Containerization overview for Go binaries.

package main

import "fmt"

func main() {
	// Multi-stage Dockerfile:
	// FROM golang:1.27 AS build
	// WORKDIR /app
	// COPY . .
	// RUN CGO_ENABLED=0 GOOS=linux go build -o /out/app .
	// FROM gcr.io/distroless/static-debian12
	// COPY --from=build /out/app /app
	// ENTRYPOINT ["/app"]

	// Cross-compile:
	// GOOS=windows GOARCH=amd64 go build
	// GOOS=darwin GOARCH=arm64 go build

	// Static binary: CGO_ENABLED=0
	// Size: use -ldflags="-s -w" to strip symbols.
	fmt.Println("Go builds static binaries; great for containers.")
}
