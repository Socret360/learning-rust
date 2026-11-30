# vector_fruit_salad — reflection

Course: Data Engineering with Rust · Module: Rust Data Structures: Collections

## Reflection questions

### 1. What is a Vector in Rust and how is it different from arrays?

It is a data structure that allows for storing of collections of values of the same type. It is different from arrays in that the number of elements can grow or shrink at runtime.

Why it can grow: an array's length is part of its type (`[f32; 9]` and
`[f32; 10]` are different types), so its size is known at compile time and it
can live on the stack. A `Vec<T>` is a small struct on the stack (pointer,
length, capacity) that points to a buffer on the heap, and that buffer is
reallocated (doubled) when it runs out of capacity. This is the same design as
my `dsa/dynamic_array`.

### 2. What is the use of the `SliceRandom` trait from the `rand` crate in the program?

It is to bring to scope the shuffle method.

A trait's methods can only be called when the trait is in scope (Book Ch 10.2).
Removing the `use` gives `E0599: no method named 'shuffle' found for struct
Vec<&str>`, with the help "items from traits can only be used if the trait is
in scope". `rand::seq::SliceRandom` and `rand::prelude::SliceRandom` are the
same trait; `prelude` re-exports it with `pub use`.

`SliceRandom` is implemented for `[T]`, not `Vec<T>`. `fruit.shuffle(&mut rng)`
still works because the compiler derefs the `Vec` into a slice automatically
(deref coercion; `shuffle` takes `&mut self`, so it uses `DerefMut`). Nothing is
copied: the slice is just a pointer and length viewing the `Vec`'s buffer.

### 3. Why is the `enumerate()` method used while printing the fruits? What functionality does it provide?

it allows for accessing the indices of each element in a collection.

In this program the index is used to detect the last fruit, so `", "` is
printed between fruits but not after the last one, and the final `println!`
ends the line. Without it, every fruit would be followed by a trailing comma
and the output would have no final newline. (`fruit.join(", ")` would do the
same in one line; `join` is also a slice method reached through deref.)

## Challenge questions

Each challenge is a binary in `src/bin/`; run with
`cargo run --bin challenge_<n>`.

- [ ] 1. Modify the program to accept fruits from the user and then add them
      to the fruit salad. → `src/bin/challenge_1.rs`
- [ ] 2. The `SliceRandom` trait provides a method
      `choose(&self, rng: &R) -> Option<&T>`. Use it to select a random fruit
      from the salad. → `src/bin/challenge_2.rs`
- [ ] 3. Create a feature in the program to add a specific number of random
      fruits (selected from a predefined list) to the salad.
      → `src/bin/challenge_3.rs`
