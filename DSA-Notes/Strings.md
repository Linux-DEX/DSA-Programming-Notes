# Strings

A string is a sequence of characters. Most string problems reuse array techniques plus character properties.

## 1. Basic Operations

- Length, concatenation, substring, comparison.
- Access by index: `O(1)`.
- Concatenation in mutable strings: `O(N)`.

## 2. Common String Problems

### Palindrome Check

Compare characters from both ends moving inward.

- Time: `O(N)`, Space: `O(1)`.

### Anagram Check

Two strings are anagrams if they have the same character counts.

- Use a frequency array of size 26 (for lowercase letters).
- Time: `O(N)`, Space: `O(1)` (fixed alphabet).

### Reverse a String

Swap characters from both ends.

- Time: `O(N)`, Space: `O(1)` (in place) or `O(N)` (new string).

### Longest Common Prefix

Compare characters column by column across all strings.

- Time: `O(N * M)` where `N` is number of strings and `M` is min length.

### Substring Search (Naive)

Check every starting position.

- Time: `O(N * M)` worst case.

### Pattern Matching (KMP)

Use a prefix function (LPS array) to skip comparisons.

- Time: `O(N + M)`, Space: `O(M)`.

## 3. String to Number

- Parse digits, handle sign, check overflow.
- Time: `O(N)`.

## 4. Useful Techniques

- Two pointers.
- Sliding window.
- Hashing / frequency maps.
- Trie for prefix queries.