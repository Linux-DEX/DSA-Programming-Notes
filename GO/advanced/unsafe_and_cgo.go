// unsafe_and_cgo.go
// unsafe package and cgo: low-level and C interop.

package main

/*
#include <stdlib.h>
#include <string.h>
*/
import "C"

import (
	"fmt"
	"unsafe"
)

func main() {
	// unsafe.Pointer conversions.
	var x int64 = 42
	p := unsafe.Pointer(&x)
	pp := (*int64)(p)
	fmt.Println(*pp)

	// unsafe.Sizeof, Alignof, Offsetof.
	type S struct {
		A int8
		B int64
	}
	fmt.Println("size:", unsafe.Sizeof(S{}), "align:", unsafe.Alignof(S{}))

	// cgo: call C.
	cs := C.CString("hello from C")
	defer C.free(unsafe.Pointer(cs))
	n := C.strlen(cs)
	fmt.Println("strlen:", n)
	buf := C.malloc(16)
	defer C.free(buf)
	C.strcpy((*C.char)(buf), cs)
	fmt.Println("c str:", C.GoString((*C.char)(buf)))
}
