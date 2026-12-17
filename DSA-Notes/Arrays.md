# Arrays

## 1. Largest Element in Array

Find the largest element in an array by scanning all elements and keeping the maximum found so far.


**Time Complexity**

- `O(N)` where `N` is the number of elements.

## 2. Second Largest Element in Array

Find the second largest distinct element in an array.

- Brute force: sort the array, then scan from the end for an element different from the largest. `O(N log N)`.
- Better: two passes, first find largest, then find largest element smaller than it. `O(2N)`.
- Optimal: single pass tracking both largest and second largest. `O(N)`.


## 3. Check if Array is Sorted

Check whether an array is sorted in non-decreasing order by comparing adjacent elements.


**Time Complexity**

- `O(N)`

## 4. Remove Duplicates from Sorted Array

Remove duplicate elements from a sorted array in place.

- Brute force: use a set, then copy back. `O(N log N)`.
- Optimal: two-pointer in place. `O(N)`.


## 5. Count Occurrences of a Number

Count how many times a number appears in an array using a hash array when the value range is small.


**Time Complexity**

- `O(N)` for building, `O(1)` per query.