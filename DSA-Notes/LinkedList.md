# Linked List

A linked list is a linear data structure where elements (nodes) are linked using pointers.

## 1. Node Structure (C++)

```cpp
class Node {
  public:
    int data;
    Node* next;
    Node(int val) {
      data = val;
      next = nullptr;
    }
};
```

## 2. Types

- **Singly Linked List**: each node points to the next node.
- **Doubly Linked List**: each node points to next and previous.
- **Circular Linked List**: last node points back to the first.

## 3. Basic Operations

| Operation | Singly | Doubly |
|-----------|--------|--------|
| Access | `O(N)` | `O(N)` |
| Insert at head | `O(1)` | `O(1)` |
| Insert at tail | `O(N)` (or `O(1)` with tail pointer) | `O(1)` with tail pointer |
| Delete at head | `O(1)` | `O(1)` |
| Delete by value | `O(N)` | `O(N)` |
| Search | `O(N)` | `O(N)` |

## 4. Traversal

```cpp
Node* current = head;
while (current != nullptr) {
    cout << current->data << " -> ";
    current = current->next;
}
cout << "null" << endl;
```

## 5. Common Problems

- Reverse a linked list (iterative and recursive).
- Detect a cycle (Floyd's slow and fast pointers).
- Find the middle node.
- Merge two sorted lists.
- Remove duplicates from a sorted list.
- Intersection of two linked lists.