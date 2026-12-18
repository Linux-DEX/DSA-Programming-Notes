// slog_logging.go
// Structured logging with log/slog.

package main

import (
	"log/slog"
	"os"
)

func main() {
	// Default text handler.
	slog.Info("user login", "user", "ada", "id", 42)

	// JSON handler.
	logger := slog.New(slog.NewJSONHandler(os.Stdout, &slog.HandlerOptions{Level: slog.LevelDebug}))
	logger.Debug("debug msg", "key", "value")
	logger.Warn("warn msg")
	logger.Error("error msg", "err", "boom")

	// Grouped attributes.
	logger.Info("request", slog.Group("http", "method", "GET", "path", "/x"))

	// Context-aware (pass ctx to methods accepting context).
}
