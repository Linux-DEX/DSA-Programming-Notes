# Basic Math for DSA

## 1. Common Operations

- Count digits of a number: divide by 10 until 0.
- Reverse a number: build reversed number digit by digit.
- Palindrome number: reverse and compare.
- Armstrong number: sum of digits raised to power of digit count.
- GCD / LCM: Euclidean algorithm.
- Check prime: trial division up to `sqrt(N)`.

## 2. Divisors

- Naive: loop `1..N`, `O(N)`.
- Optimized: loop `1..sqrt(N)`, collect pairs. `O(sqrt(N))`.

## 3. Modular Arithmetic

- `(a + b) % m = ((a % m) + (b % m)) % m`
- `(a * b) % m = ((a % m) * (b % m)) % m`
- Fast exponentiation: `O(log N)`.

## 4. Bit Manipulation (related)

- Check even/odd: `n & 1`.
- Set bit: `n | (1 << i)`.
- Clear bit: `n & ~(1 << i)`.
- Toggle bit: `n ^ (1 << i)`.
- Count set bits: Brian Kernighan: `n &= (n - 1)`.
- Check power of two: `n > 0 && (n & (n - 1)) == 0`.

## 5. Common Problems

- Count primes (Sieve of Eratosthenes): `O(N log log N)`.
- Power of a number (fast exponentiation).
- Factorial with large numbers (use big integers or mod).
- Missing number in array (XOR trick).