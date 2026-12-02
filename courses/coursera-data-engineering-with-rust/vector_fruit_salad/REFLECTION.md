# vector_fruit_salad — reflection

Course: Data Engineering with Rust · Module: Rust Data Structures: Collections

## Reflection questions

Each answer is the back-and-forth with my mentor: my first answer, the
feedback, any follow-up questions and my replies, then the final answer.

### 1. What is a Vector in Rust and how is it different from arrays?

**My first answer**

> It is a data structure that allows for storing of collections of values of
> the same type. It is different from arrays in that the number of elements can
> grow or shrink at runtime.

**Feedback:** right, but incomplete. "Can grow or shrink at runtime" is true,
but it describes the behavior without explaining what makes it possible:

- An array's length is part of its type: `[f32; 9]` and `[f32; 10]` are
  different types. The size is known at compile time, so an array can live on
  the stack.
- A `Vec<T>` is a small struct (pointer, length, capacity) on the stack that
  points to a buffer on the heap. Growing it means reallocating that buffer.

I already built this: `dsa/dynamic_array` *is* this design, so the answer
should make that connection.

**Final answer**

A `Vec<T>` is a growable collection of values of one type. An array's length
is part of its type (`[T; N]`), so it is fixed at compile time and the array
can live on the stack. A `Vec<T>` is a pointer, length, and capacity on the
stack pointing to a heap buffer; when it runs out of capacity it reallocates
(doubling), which is why it can grow at runtime. Same design as my
`dsa/dynamic_array`.

### 2. What is the use of the `SliceRandom` trait from the `rand` crate in the program?

**My first answer**

> It is to bring to scope the shuffle method.

**Feedback:** correct, but missing the rule behind it: a trait's methods can
only be called when the trait is in scope (Book Ch 10.2).

**Follow-up:** comment out `use rand::seq::SliceRandom;`, run `cargo build`,
and read the error.

**My reply:** the compiler output:

```text
error[E0599]: no method named `shuffle` found for struct `Vec<&str>` in the current scope
  --> src/main.rs:23:11
   |
23 |     fruit.shuffle(&mut rng);
   |           ^^^^^^^ method not found in `Vec<&str>`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `SliceRandom` which provides `shuffle` is implemented but not in scope; perhaps you want to import it
   |
 8 + use rand::prelude::SliceRandom;
```

**Feedback:** the first help line is the rule itself. The compiler suggested
`rand::prelude::SliceRandom` while my code uses `rand::seq::SliceRandom`: they
are the same trait, because `prelude` re-exports it with `pub use` (the
re-export idiom from my review list, in a real crate).

**Follow-up:** in `rand`'s `seq/mod.rs`, what type is `SliceRandom`
implemented for?

**My reply:** it is implemented for `[T]`.

**Follow-up:** then how does `fruit.shuffle(...)` compile on a `Vec`? Hint: I
already relied on this in `median_mode`, passing `&mut values` (a `Vec<i32>`)
to `fn median(vec: &mut [i32])`.

**My reply:** it derefs the vec into a slice automatically.

**Feedback:** correct. Precisely: `shuffle` takes `&mut self`, so the compiler
uses `DerefMut` and turns the call into roughly
`(&mut fruit[..]).shuffle(&mut rng)`. Nothing is copied; a slice is a pointer
and length viewing the `Vec`'s buffer. This is why `fn blur(pixels: &[u8])`
costs nothing to call on a `Vec<u8>` image. (Book Ch 15.2, "Implicit Deref
Coercions".)

**Final answer**

`SliceRandom` provides `shuffle` (and `choose`), and a trait's methods are only
callable when the trait is in scope, hence the `use`; without it the build
fails with `E0599`. The trait is implemented for slices `[T]`, not `Vec<T>`;
`fruit.shuffle(&mut rng)` works because the compiler deref-coerces the `Vec`
into a `&mut [T]` via `DerefMut`, with no copy.

### 3. Why is the `enumerate()` method used while printing the fruits? What functionality does it provide?

**My first answer**

> it allows for accessing the indices of each element in a collection.

**Feedback:** this says what `enumerate()` does in general, not why *this*
program uses it.

**Follow-up:** what does the loop do with `i`, and what would the output look
like without `enumerate()` and the `if`?

**My reply:** it would print every fruit followed by a trailing comma.

**Feedback:** correct, and there is a second bug: the only `println!` is in the
`else` branch, so the output would also have no final newline. A one-line
alternative is `println!("{}", fruit.join(", "))`; `join` is another slice
method reached through the same deref coercion.

**Final answer**

`enumerate()` yields `(index, item)` pairs. This program uses the index to
detect the last fruit, so `", "` goes between fruits but not after the last
one, and the final `println!` ends the line. Without it, every fruit would get
a trailing comma and the output would have no newline.

## Challenge questions

Each challenge is a binary in `src/bin/`; run with
`cargo run --bin challenge_<n>`.

- [x] 1. Modify the program to accept fruits from the user and then add them
      to the fruit salad. → `src/bin/challenge_1.rs`
- [x] 2. The `SliceRandom` trait provides a method
      `choose(&self, rng: &R) -> Option<&T>`. Use it to select a random fruit
      from the salad. → `src/bin/challenge_2.rs`
- [x] 3. Create a feature in the program to add a specific number of random
      fruits (selected from a predefined list) to the salad.
      → `src/bin/challenge_3.rs`
