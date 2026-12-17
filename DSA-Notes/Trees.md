# Trees

A tree is a hierarchical, non-linear data structure with a root node and child nodes.

## 1. Binary Tree

Each node has at most two children: left and right.

```cpp
struct Node {
    int data;
    Node* left;
    Node* right;
    Node(int val) { data = val; left = right = nullptr; }
};
```

## 2. Traversals

- **Inorder (Left, Root, Right)**: gives sorted order for BST.
- **Preorder (Root, Left, Right)**: used to copy/serialize a tree.
- **Postorder (Left, Right, Root)**: used to delete a tree.
- **Level order (BFS)**: visit level by level.

Time: `O(N)` for all. Space: `O(H)` for DFS recursion, `O(N)` for BFS.

## 3. Binary Search Tree (BST)

For every node: left subtree values < node value < right subtree values.

| Operation | Average | Worst |
|-----------|---------|-------|
| Search | `O(log N)` | `O(N)` |
| Insert | `O(log N)` | `O(N)` |
| Delete | `O(log N)` | `O(N)` |

Worst case occurs when the tree becomes a skewed chain.

## 4. Common Problems

- Height / depth of a tree.
- Diameter of a binary tree.
- Check if two trees are identical.
- Lowest common ancestor (LCA).
- Validate BST.
- Mirror / invert a binary tree.
- Maximum path sum.

## 5. Balanced Trees (concept)

- **AVL Tree**: self-balancing BST, height difference at most 1.
- **Red-Black Tree**: balanced BST with color properties.
- These keep operations at `O(log N)` even in worst case.