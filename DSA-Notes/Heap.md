# Heap

A heap is a complete binary tree that satisfies the heap property.

## 1. Types

- **Max Heap**: parent value >= children values. Root is the maximum.
- **Min Heap**: parent value <= children values. Root is the minimum.

## 2. Array Representation

For 0-based index `i`:

- Parent: `(i - 1) / 2`
- Left child: `2i + 1`
- Right child: `2i + 2`

## 3. Operations

| Operation | Time |
|-----------|------|
| Insert | `O(log N)` |
| Extract min/max | `O(log N)` |
| Peek min/max | `O(1)` |
| Heapify (build heap) | `O(N)` |
| Delete arbitrary | `O(log N)` |

## 4. Priority Queue

A priority queue serves elements by priority, not insertion order. Usually implemented with a heap.

## 5. Common Problems

- K largest / smallest elements.
- Sort an array using heap sort.
- Merge K sorted arrays.
- Find median in a data stream (two heaps).
- Top K frequent elements.