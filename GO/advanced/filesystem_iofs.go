// filesystem_iofs.go
// io/fs and filepath: walking, fs.FS.

package main

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
)

func main() {
	// Walk directory.
	filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		fmt.Println(path, d.IsDir())
		return nil
	})

	// fs.FS interface (used by embed, os.DirFS).
	fsys := os.DirFS(".")
	data, _ := fs.ReadFile(fsys, "go.mod")
	_ = data
	entries, _ := fs.ReadDir(fsys, ".")
	fmt.Println("entries:", len(entries))

	// Temp files.
	tmp, _ := os.CreateTemp("", "demo-*")
	fmt.Println("tmp:", tmp.Name())
	tmp.Close()
	os.Remove(tmp.Name())
}
