// database_sql.go
// database/sql: connections, queries, transactions.

package main

import (
	"database/sql"
	"fmt"
)

func main() {
	// Register a driver via blank import, e.g.:
	// _ "github.com/mattn/go-sqlite3" or _ "modernc.org/sqlite"

	db, err := sql.Open("sqlite", ":memory:")
	if err != nil {
		fmt.Println("open err:", err)
		return
	}
	defer db.Close()

	db.SetMaxOpenConns(10)
	db.SetMaxIdleConns(5)

	_, err = db.Exec("CREATE TABLE users (id INTEGER, name TEXT)")
	if err != nil {
		fmt.Println("no driver registered (expected without blank import):", err)
		return
	}

	_, _ = db.Exec("INSERT INTO users VALUES (1, 'ada')")
	row := db.QueryRow("SELECT name FROM users WHERE id = ?", 1)
	var name string
	if err := row.Scan(&name); err != nil {
		fmt.Println("scan err:", err)
		return
	}
	fmt.Println("name:", name)

	tx, _ := db.Begin()
	_, _ = tx.Exec("INSERT INTO users VALUES (2, 'bob')")
	tx.Commit()

	rows, _ := db.Query("SELECT id, name FROM users")
	defer rows.Close()
	for rows.Next() {
		var id int
		var n string
		rows.Scan(&id, &n)
		fmt.Println(id, n)
	}
}
