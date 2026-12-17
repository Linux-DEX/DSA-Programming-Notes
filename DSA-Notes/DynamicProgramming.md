# Dynamic Programming

Dynamic programming solves problems by breaking them into overlapping subproblems and storing results to avoid recomputation.

## 1. When to Use DP

- Optimal substructure: optimal solution built from optimal sub-solutions.
- Overlapping subproblems: same subproblems recur.

## 2. Approaches

- **Memoization (Top-Down)**: recursion + cache.
- **Tabulation (Bottom-Up)**: fill a table iteratively.

## 3. Classic Problems

### Fibonacci

- Recurrence: `F(n) = F(n-1) + F(n-2)`.
- Naive recursion: `O(2^N)`.
- DP: `O(N)` time, `O(N)` or `O(1)` space.

### 0/1 Knapsack

- Max value with weight limit, each item used at most once.
- `O(N * W)` time, `O(W)` space (optimized).

### Unbounded Knapsack

- Items can be reused. `O(N * W)`.

### Longest Common Subsequence (LCS)

- `O(N * M)` time and space.

### Longest Increasing Subsequence (LIS)

- `O(N^2)` naive, `O(N log N)` with binary search.

### Edit Distance

- Min operations to convert one string to another. `O(N * M)`.

### Coin Change

- Min coins to make amount. `O(N * amount)`.

### Matrix Chain Multiplication

- Min multiplications to multiply matrices. `O(N^3)`.

### House Robber

- Max sum without picking adjacent. `O(N)`.

## 4. Tips

- Identify state: what changes between subproblems.
- Write recurrence, then optimize space.
- Draw the DP table for small inputs.