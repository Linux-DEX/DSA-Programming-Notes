// encoding_formats.go
// Encoding: JSON, XML, YAML (stdlib lacks yaml), CSV, gob, base64.

package main

import (
	"encoding/base64"
	"encoding/csv"
	"encoding/gob"
	"encoding/json"
	"encoding/xml"
	"fmt"
	"os"
	"strings"
)

type Person struct {
	Name string `json:"name" xml:"name"`
	Age  int    `json:"age" xml:"age"`
}

func main() {
	p := Person{"ada", 30}

	// JSON.
	b, _ := json.Marshal(p)
	fmt.Println("json:", string(b))
	var p2 Person
	json.Unmarshal(b, &p2)
	fmt.Printf("decoded: %+v\n", p2)

	// XML.
	xb, _ := xml.Marshal(p)
	fmt.Println("xml:", string(xb))

	// CSV.
	r := csv.NewReader(strings.NewReader("a,b\n1,2"))
	recs, _ := r.ReadAll()
	fmt.Println("csv:", recs)

	// gob.
	f, _ := os.Create("/tmp/scratchpad/x.gob")
	gob.NewEncoder(f).Encode(p)
	f.Close()
	f2, _ := os.Open("/tmp/scratchpad/x.gob")
	var p3 Person
	gob.NewDecoder(f2).Decode(&p3)
	f2.Close()
	fmt.Printf("gob: %+v\n", p3)

	// base64.
	fmt.Println("b64:", base64.StdEncoding.EncodeToString([]byte("hi")))
}
