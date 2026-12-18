// websocket.go
// WebSocket with golang.org/x/net/websocket (stdlib has no websocket).
// Using net/http hijacking to show the concept.

package main

import (
	"fmt"
	"net"
	"net/http"
)

func main() {
	// Minimal: an HTTP handler that upgrades via hijack.
	http.HandleFunc("/ws", func(w http.ResponseWriter, r *http.Request) {
		hj, ok := w.(http.Hijacker)
		if !ok {
			http.Error(w, "no hijack", 500)
			return
		}
		conn, bufrw, err := hj.Hijack()
		if err != nil {
			http.Error(w, err.Error(), 500)
			return
		}
		defer conn.Close()
		// Write a raw HTTP 101 response.
		bufrw.WriteString("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n")
		bufrw.Flush()
		fmt.Fprintln(bufrw, "upgraded (raw)")
		bufrw.Flush()
	})
	// For real websockets use golang.org/x/net/websocket or gorilla/websocket.
	l, _ := net.Listen("tcp", "127.0.0.1:0")
	fmt.Println("listening", l.Addr())
	l.Close()
	fmt.Println("websocket needs a library for framing.")
}
