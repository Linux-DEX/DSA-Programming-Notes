# Searching

## 1. Linear Search

Check each element one by one until the target is found or the list ends.

**Steps**

1. Start from the first element.
2. Compare the current element with the target.
3. If equal, return the index.
4. Otherwise move to the next element.
5. If the end is reached without a match, return not found.

**Time Complexity**

- Best: `O(1)`
- Average: `O(N)`
- Worst: `O(N)`

**Space Complexity**

- `O(1)`

## 2. Binary Search

Works only on a sorted array. Repeatedly divide the search range in half.

**Steps**

1. Set `low = 0`, `high = N - 1`.
2. Find `mid = (low + high) / 2`.
3. If `arr[mid] == target`, return `mid`.
4. If `target < arr[mid]`, search the left half: `high = mid - 1`.
5. Else search the right half: `low = mid + 1`.
6. Repeat until `low > high`.

**Time Complexity**

- Best: `O(1)`
- Average: `O(log N)`
- Worst: `O(log N)`

**Space Complexity**

- Iterative: `O(1)`
- Recursive: `O(log N)`

## 3. Lower Bound and Upper Bound

- **Lower bound**: first index where `arr[index] >= target`.
- **Upper bound**: first index where `arr[index] > target`.

Both run in `O(log N)` on a sorted array.

## 4. Common Problems

- First and last occurrence of an element.
- Count occurrences of an element.
- Search in rotated sorted array.
- Find peak element.
- Square root using binary search.