# Stack

A stack is a Last In First Out (LIFO) data structure.

## 1. Operations

- `push(x)`: add element on top. `O(1)`.
- `pop()`: remove top element. `O(1)`.
- `peek()` / `top()`: view top element. `O(1)`.
- `isEmpty()`: check if empty. `O(1)`.

## 2. Array-Based Implementation (C++)

```cpp
#define MAX 100
class Stack {
  private:
    int arr[MAX];
    int top;
  public:
    Stack() { top = -1; }
    void push(int x) {
      if (top >= MAX - 1) { cout << "overflow\n"; return; }
      arr[++top] = x;
    }
    int pop() {
      if (top < 0) { cout << "underflow\n"; return -1; }
      return arr[top--];
    }
    int peek() { return (top < 0) ? -1 : arr[top]; }
    bool isEmpty() { return top == -1; }
};
```

## 3. Applications

- Function call stack and recursion.
- Expression evaluation (infix, postfix, prefix).
- Balanced parentheses check.
- Undo/redo operations.
- Backtracking.

## 4. Common Problems

- Valid parentheses.
- Next greater element.
- Min stack (track minimum in `O(1)`).
- Evaluate postfix expression.
- Sort a stack using another stack.