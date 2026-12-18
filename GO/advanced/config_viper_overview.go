// config_viper_overview.go
// Configuration: env, files, viper overview.

package main

import (
	"fmt"
	"os"
)

func main() {
	// Environment variables.
	os.Setenv("APP_PORT", "8080")
	fmt.Println("PORT:", os.Getenv("APP_PORT"))

	// Simple config struct + env tags (use envconfig or viper).
	type Config struct {
		Port int    `env:"APP_PORT" envDefault:"3000"`
		Host string `env:"APP_HOST" envDefault:"localhost"`
	}
	// With envconfig: envconfig.Process("app", &cfg)

	// viper (github.com/spf13/viper) supports yaml/json/toml + env + flags.
	fmt.Println("viper merges config sources; envconfig for env-only.")
}
