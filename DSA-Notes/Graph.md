# Graph

A graph is a set of vertices (nodes) connected by edges.

## 1. Types

- **Directed / Undirected**
- **Weighted / Unweighted**
- **Cyclic / Acyclic** (DAG = directed acyclic graph)
- **Connected / Disconnected**

## 2. Representations

- **Adjacency Matrix**: `O(V^2)` space. Good for dense graphs.
- **Adjacency List**: `O(V + E)` space. Good for sparse graphs.

## 3. Traversals

- **BFS (Breadth First Search)**: uses a queue. `O(V + E)`.
- **DFS (Depth First Search)**: uses a stack / recursion. `O(V + E)`.

## 4. Common Algorithms

### Shortest Path

- **Dijkstra**: non-negative weights. `O((V + E) log V)`.
- **Bellman-Ford**: handles negative weights. `O(V * E)`.
- **Floyd-Warshall**: all pairs shortest path. `O(V^3)`.

### Minimum Spanning Tree

- **Kruskal**: sort edges, union-find. `O(E log E)`.
- **Prim**: grow from a vertex. `O((V + E) log V)`.

### Other

- Topological sort (DAG).
- Detect cycle (directed and undirected).
- Number of connected components.
- Bipartite check.

## 5. Common Problems

- Clone a graph.
- Course schedule (topological sort).
- Rotten oranges (BFS).
- Word ladder.