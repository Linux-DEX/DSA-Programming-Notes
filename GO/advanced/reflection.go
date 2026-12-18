// reflection.go
// Reflection: inspect and modify values at runtime via reflect.

package main

import (
	"fmt"
	"reflect"
)

type Person struct {
	Name string `json:"name"`
	Age  int    `json:"age"`
}

func main() {
	p := Person{Name: "Ada", Age: 30}
	v := reflect.ValueOf(p)
	t := v.Type()
	fmt.Println("type:", t.Name())
	for i := 0; i < v.NumField(); i++ {
		f := t.Field(i)
		fmt.Printf("field %s = %v (tag: %s)\n", f.Name, v.Field(i), f.Tag.Get("json"))
	}

	// Modify via pointer.
	pv := reflect.ValueOf(&p).Elem()
	pv.FieldByName("Age").SetInt(31)
	fmt.Printf("updated: %+v\n", p)

	// Type assertion / kind checks.
	x := interface{}(42)
	rv := reflect.ValueOf(x)
	fmt.Println("kind:", rv.Kind(), "int?", rv.Kind() == reflect.Int)

	// Function call via reflection.
	fn := reflect.ValueOf(add)
	res := fn.Call([]reflect.Value{reflect.ValueOf(2), reflect.ValueOf(3)})
	fmt.Println("reflect call:", res[0].Int())
}

func add(a, b int) int { return a + b }
