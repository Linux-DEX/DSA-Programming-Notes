# Greedy

A greedy algorithm builds a solution step by step, always choosing the locally optimal choice, hoping it leads to a globally optimal solution.

## 1. When to Use Greedy

- Problem has greedy choice property: a local optimal choice leads to global optimum.
- Optimal substructure.

Greedy does not always work; verify with proofs or counterexamples.

## 2. Classic Problems

### Activity Selection

- Sort by finish time, pick non-overlapping activities.
- `O(N log N)`.

### Fractional Knapsack

- Take items by value/weight ratio. `O(N log N)`.

### Jump Game

- Track the farthest reachable index. `O(N)`.

### Huffman Coding

- Build a min-heap of frequencies, merge smallest two.
- `O(N log N)`.

### Minimum Number of Platforms

- Sort arrivals and departures, use two pointers. `O(N log N)`.

### Gas Station

- If total gas >= total cost, a solution exists; find start index. `O(N)`.

## 3. Greedy vs DP

- Greedy makes one choice and never revisits.
- DP considers all choices and may revisit subproblems.