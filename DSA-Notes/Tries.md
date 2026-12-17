# Trie (Prefix Tree)

A trie is a tree-like data structure for storing strings, where each node represents a character.

## 1. Structure

```cpp
struct TrieNode {
    TrieNode* children[26];
    bool isEnd;
    TrieNode() {
        for (int i = 0; i < 26; i++) children[i] = nullptr;
        isEnd = false;
    }
};
```

## 2. Operations

- **Insert**: walk/create nodes for each character, mark last as end. `O(L)` where `L` is word length.
- **Search**: walk nodes; if all exist and last is end, found. `O(L)`.
- **Prefix search**: walk nodes for prefix; if reachable, prefix exists. `O(L)`.
- **Delete**: unmark end, remove nodes with no other children. `O(L)`.

## 3. Space

- `O(N * L)` worst case where `N` is number of words and `L` is average length.

## 4. Applications

- Autocomplete / search suggestions.
- Spell checker.
- IP routing (longest prefix match).
- Word games (Boggle).

## 5. Common Problems

- Implement trie.
- Longest common prefix using trie.
- Word search II.
- Replace words.