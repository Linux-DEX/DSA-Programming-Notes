// anonymous_struct.go
// Anonymous (embedded) structs and fields.

package main

import "fmt"

type Details struct {
	Name       string
	Enrollment int
}

type Student struct {
	Details // embedded (anonymous) field
	GPA     float64
}

func main() {
	student := Student{
		Details: Details{Name: "A", Enrollment: 12345},
		GPA:     3.8,
	}
	// Promoted fields.
	fmt.Println("Name:", student.Name)
	fmt.Println("Enrollment:", student.Enrollment)
	fmt.Println("GPA:", student.GPA)

	// Anonymous struct literal (no type name).
	point := struct {
		X int
		Y int
	}{X: 1, Y: 2}
	fmt.Println("point:", point)
}
