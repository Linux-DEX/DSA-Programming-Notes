// crypto_hashing.go
// Crypto and hashing: sha256, bcrypt/argon2 overview, aes.

package main

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
)

func main() {
	// Hashing.
	h := sha256.Sum256([]byte("hello"))
	fmt.Println("sha256:", hex.EncodeToString(h[:]))

	// AES-GCM encryption.
	key := make([]byte, 32)
	rand.Read(key)
	block, _ := aes.NewCipher(key)
	gcm, _ := cipher.NewGCM(block)
	nonce := make([]byte, gcm.NonceSize())
	rand.Read(nonce)
	ct := gcm.Seal(nil, nonce, []byte("secret"), nil)
	fmt.Println("cipher len:", len(ct))

	pt, _ := gcm.Open(nil, nonce, ct, nil)
	fmt.Println("plain:", string(pt))

	// For passwords use golang.org/x/crypto/bcrypt or argon2.
	fmt.Println("use bcrypt/argon2 for passwords, not sha256.")
}
