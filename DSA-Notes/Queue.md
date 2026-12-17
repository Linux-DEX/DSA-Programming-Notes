# Queue

A queue is a First In First Out (FIFO) data structure.

## 1. Operations

- `enqueue(x)`: add element at rear. `O(1)`.
- `dequeue()`: remove element from front. `O(1)`.
- `peek()` / `front()`: view front element. `O(1)`.
- `isEmpty()`: check if empty. `O(1)`.

## 2. Circular Array Implementation (C++)

```cpp
#define MAX 100
class Queue {
  private:
    int arr[MAX];
    int front, rear, count;
  public:
    Queue() { front = 0; rear = -1; count = 0; }
    void enqueue(int x) {
      if (count >= MAX) { cout << "overflow\n"; return; }
      rear = (rear + 1) % MAX;
      arr[rear] = x;
      count++;
    }
    int dequeue() {
      if (count == 0) { cout << "underflow\n"; return -1; }
      int val = arr[front];
      front = (front + 1) % MAX;
      count--;
      return val;
    }
    int peek() { return (count == 0) ? -1 : arr[front]; }
    bool isEmpty() { return count == 0; }
};
```

## 3. Types

- **Simple Queue**: basic FIFO.
- **Circular Queue**: rear wraps to front to reuse space.
- **Deque**: insert/remove at both ends.
- **Priority Queue**: highest priority served first (uses heap).

## 4. Applications

- CPU scheduling, task queues.
- Breadth-first search (BFS).
- Buffering (IO, streaming).
- Print spooling.

## 5. Common Problems

- Implement queue using two stacks.
- Sliding window maximum.
- Generate binary numbers from 1 to N.