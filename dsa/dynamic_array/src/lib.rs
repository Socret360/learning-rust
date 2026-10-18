//! A growable, contiguous array built from scratch on `Box<[Option<T>]>`,
//! without using `Vec`.
//!
//! The array tracks two numbers: `len`, the number of elements stored, and
//! `capacity`, the number of slots allocated. Invariant: `len <= capacity`, and
//! only slots `0..len` hold elements.
//!
//! When `push` finds the array full, it grows the capacity (0 becomes 1,
//! otherwise it doubles) and moves every element into the new buffer with
//! `Option::take`. Elements are moved, never cloned, so `T` does not need to
//! be `Clone`.
//!
//! # Complexity
//!
//! | Operation                       | Worst | Amortized |
//! |---------------------------------|-------|-----------|
//! | `get`                           | O(1)  | O(1)      |
//! | `push`                          | O(n)  | O(1)      |
//! | `pop`                           | O(1)  | O(1)      |
//! | `len` / `capacity` / `is_empty` | O(1)  | O(1)      |
//! | `with_capacity(n)`              | O(n)  | O(n)      |
//!
//! Space: O(n). Right after a grow, up to half the slots are empty, so at most
//! about `2n` slots are allocated.
//!
//! Why amortized O(1): doubling means n pushes trigger copies of
//! 1 + 2 + 4 + ... < 2n elements in total. Growing by +1 instead would cost
//! 0 + 1 + ... + (n - 1) = n(n - 1)/2, which is O(n²).
//!
//! Use `with_capacity` when the final size is known (for example
//! `width * height` pixels) to avoid any grow in a hot loop.
//!
//! # Design note
//!
//! `std::vec::Vec` stores uninitialized memory (`MaybeUninit<T>`) instead of
//! `Option<T>`, so it doesn't pay for an extra tag in each slot. This crate
//! trades that space for staying entirely in safe Rust.

pub struct DynArray<T> {
    buf: Box<[Option<T>]>,
    len: usize,
}

impl<T> Default for DynArray<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> DynArray<T> {
    pub fn new() -> Self {
        Self::with_capacity(0)
    }

    pub fn with_capacity(n: usize) -> Self {
        let new_buf = (0..n).map(|_| None).collect();
        Self {
            buf: new_buf,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }

        self.buf[i].as_ref()
    }

    pub fn push(&mut self, value: T) {
        if self.len == self.capacity() {
            self.grow();
        }

        self.buf[self.len] = Some(value);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let value = self.buf[self.len - 1].take();
        self.len -= 1;

        value
    }

    fn grow(&mut self) {
        let new_cap = if self.capacity() == 0 {
            1
        } else {
            self.capacity() * 2
        };
        let mut new_buf: Box<[Option<T>]> = Self::with_capacity(new_cap).buf;
        for i in 0..self.len {
            new_buf[i] = self.buf[i].take();
        }
        self.buf = new_buf;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_is_empty() {
        let result: DynArray<u32> = DynArray::new();
        assert_eq!(result.len(), 0);
        assert_eq!(result.capacity(), 0);
        assert!(result.is_empty());
    }

    #[test]
    fn get_on_new() {
        let result: DynArray<u32> = DynArray::new();
        assert_eq!(result.get(0), None);
    }

    #[test]
    fn get_huge_index_on_empty() {
        let a: DynArray<u32> = DynArray::new();
        assert_eq!(a.get(usize::MAX), None);
    }

    #[test]
    fn values_survive_first_grow() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1); // cap 0 -> 1
        a.push(2); // cap 1 -> 2: slot 0 must be moved across
        assert_eq!(a.get(0), Some(&1));
        assert_eq!(a.get(1), Some(&2));
    }

    #[test]
    fn push_one_then_get() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(10);
        assert_eq!(a.len(), 1);
        assert!(!a.is_empty());
        assert_eq!(a.get(0), Some(&10));
    }

    #[test]
    fn get_at_len_is_none() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1);
        a.push(2);
        assert_eq!(a.get(2), None); // off-by-one guard
    }

    #[test]
    fn push_from_zero_capacity() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1);
        assert!(a.capacity() >= 1);
    }

    #[test]
    fn capacity_doubles() {
        let mut a: DynArray<u32> = DynArray::new();
        let mut prev = a.capacity();
        for i in 0..100 {
            a.push(i);
            let cap = a.capacity();
            assert!(
                a.len() <= cap,
                "invariant broken: len {} > cap {}",
                a.len(),
                cap
            );
            if cap != prev {
                assert!(prev == 0 || cap == prev * 2, "grew {prev} -> {cap}");
                prev = cap;
            }
        }
    }

    #[test]
    fn push_many_keeps_values() {
        let mut a: DynArray<u32> = DynArray::new();
        for i in 0..1000 {
            a.push(i);
        }
        assert_eq!(a.len(), 1000);
        for i in 0..1000 {
            assert_eq!(a.get(i as usize), Some(&i));
        }
    }

    #[test]
    fn works_with_non_copy_type() {
        let mut a: DynArray<String> = DynArray::new();
        a.push(String::from("left"));
        a.push(String::from("right"));
        a.push(String::from("thumb")); // forces a grow that moves Strings
        assert_eq!(a.get(0), Some(&String::from("left")));
        assert_eq!(a.get(2), Some(&String::from("thumb")));
    }

    #[test]
    fn pop_empty_is_none() {
        let mut a: DynArray<u32> = DynArray::new();
        assert_eq!(a.pop(), None);
        assert_eq!(a.len(), 0); // must not underflow
    }

    #[test]
    fn pop_is_lifo() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1);
        a.push(2);
        a.push(3);
        assert_eq!(a.pop(), Some(3));
        assert_eq!(a.pop(), Some(2));
        assert_eq!(a.pop(), Some(1));
        assert_eq!(a.pop(), None);
        assert!(a.is_empty());
    }

    #[test]
    fn pop_hides_old_index_and_keeps_capacity() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1);
        a.push(2);
        let cap = a.capacity();
        a.pop();
        assert_eq!(a.get(1), None);
        assert_eq!(a.capacity(), cap); // pop never shrinks
    }

    #[test]
    fn push_after_pop_reuses_slot() {
        let mut a: DynArray<u32> = DynArray::new();
        a.push(1);
        a.push(2);
        a.pop();
        a.push(99);
        assert_eq!(a.len(), 2);
        assert_eq!(a.get(1), Some(&99));
    }

    #[test]
    fn with_capacity_does_not_grow_until_full() {
        let mut a: DynArray<u32> = DynArray::with_capacity(8);
        assert_eq!(a.capacity(), 8);
        assert!(a.is_empty());
        for i in 0..8 {
            a.push(i);
        }
        assert_eq!(a.capacity(), 8); // no grow yet
        a.push(8);
        assert_eq!(a.capacity(), 16);
    }

    #[test]
    fn with_capacity_zero_still_works() {
        let mut a: DynArray<u32> = DynArray::with_capacity(0);
        a.push(1);
        assert_eq!(a.get(0), Some(&1));
    }

    #[test]
    fn with_capacity_get_is_none_below_capacity() {
        let a: DynArray<u32> = DynArray::with_capacity(4);
        assert_eq!(a.get(0), None); // allocated slot, but not an element
    }
}
