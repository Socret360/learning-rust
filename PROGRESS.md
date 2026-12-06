# Progress

Last updated: 2026-12-02
Book: *The Rust Programming Language*, 3rd edition (Rust 1.90+, edition 2024).
Course: Duke *Rust Programming* specialization (Coursera).

## Current position

- Reading: **Ch 8 — Common Collections**. All three sections' code-alongs
  are done in `collections` (Vec, String, HashMap; committed in `rpb: proj:
  collections`). Of the three end-of-chapter exercises, `median_mode` is done
  (sort a `&mut` slice, average the middle pair, mode via the `entry` API, both
  return `Option` for empty input; committed). `pig_latin` and `employees` are
  scaffolded only (TODO stubs, not committed). Ch 8 closes when both are done.
- Coursera Course 2: `vector_fruit_salad` is complete. Lab committed; all three
  `REFLECTION.md` answers recorded; challenges 1-3 done in `src/bin/` and
  clippy clean, **not yet committed**. Challenge 1: comma-separated user input
  via `split(',').map(|s| s.trim()).filter(|s| !s.is_empty())` into
  `extend` (zero-copy `&str` borrows of the input). Challenge 2: `choose` with
  `match` on `Option<&&str>`, binding without `mut` because `choose` takes
  `&self`. Challenge 3: `choose_multiple` from a pool into the salad, then
  `shuffle`, and invalid input handled with `match` + `return` instead of a
  panic.
- Ch 7 code-alongs are done in `restaurant` (library crate + binary in one
  package; `mod` tree, `pub` on structs vs enums, `crate::`/`super::` paths,
  `use`, and `front_of_house` split into `front_of_house.rs` +
  `front_of_house/hosting.rs`) and `backyard` (`garden/vegetables.rs`,
  `use crate::garden::vegetables::Asparagus`). Both build. Committed in
  `rpb: ch7: packages, crates, and modules`.
- Ch 6 code-alongs are done in `enums` (variants, `Option`, `match`,
  `if let`, `let...else`). Committed in `rpb: ch6: enums and pattern matching`.
- Ch 5 code-alongs are done: `structs` (definition, instantiation, field
  shorthand, struct update syntax, tuple structs) and `rectangles`
  (`&Rectangle` + `#[derive(Debug)]` + `dbg!`, then `impl`, `&self`,
  `can_hold`, `Rectangle::square`). Committed in `rpb: ch5: structs and
  methods`.
- Ch 4 code-alongs are done: ownership, references, and slices (`first_word` in
  `ownership`), plus `string_type` and `variable_scope`.
- DSA: Tier 1 started. `dsa/dynamic_array` is done (committed in
  `dsa: dynamic_array`): `DynArray<T>` on `Box<[Option<T>]>` with no `Vec`,
  `new`/`with_capacity`/`len`/`capacity`/`is_empty`/`get`/`push`/`pop`/
  `Default`, doubling growth (0 → 1) that moves elements with `Option::take`,
  17 tests, clippy clean, and a `//!` crate doc with the complexity table.
  Complexity derived by hand: +1 growth is O(n²) total (Gauss sum), doubling is
  < 2n copies, so `push` is amortized O(1), worst case O(n).

## Book checklist

Projects live in `books/the-rust-programming-language/` and are noted
in parentheses.

- [x] Ch 1 — Getting Started (`hello_world`, `hello_cargo`)
  - [x] Installation
  - [x] Hello, World!
  - [x] Hello, Cargo!
- [x] Ch 2 — Programming a Guessing Game (`guessing_game`)
- [x] Ch 3 — Common Programming Concepts
  - [x] Variables and Mutability (`variables`)
  - [x] Data Types (`no_type_annotations`)
  - [x] Functions (`functions`)
  - [x] Comments
  - [x] Control Flow (`branches`, `loops`, `temperatures`, `fibonacci`)
- [x] Ch 4 — Understanding Ownership (`ownership`, `string_type`,
      `variable_scope`)
  - [x] What is Ownership?
  - [x] References and Borrowing
  - [x] The Slice Type
- [x] Ch 5 — Using Structs to Structure Related Data (`structs`, `rectangles`)
  - [x] Defining and Instantiating Structs
  - [x] An Example Program Using Structs
  - [x] Methods
- [x] Ch 6 — Enums and Pattern Matching (`enums`)
  - [x] Defining an Enum
  - [x] The `match` Control Flow Construct
  - [x] Concise Control Flow with `if let` and `let...else`
- [x] Ch 7 — Packages, Crates, and Modules (`restaurant`, `backyard`)
  - [x] Packages and Crates
  - [x] Control Scope and Privacy with Modules
  - [x] Paths for Referring to an Item in the Module Tree
  - [x] Bringing Paths Into Scope with the `use` Keyword
  - [x] Separating Modules into Different Files
- [ ] Ch 8 — Common Collections (`collections`; exercises: `median_mode`,
      `pig_latin`, `employees`)
  - [x] Storing Lists of Values with Vectors
  - [x] Storing UTF-8 Encoded Text with Strings
  - [x] Storing Keys with Associated Values in Hash Maps
  - [ ] Exercises: [x] median/mode, [ ] Pig Latin, [ ] employees
- [ ] Ch 9 — Error Handling
  - [ ] Unrecoverable Errors with `panic!`
  - [ ] Recoverable Errors with `Result`
  - [ ] To `panic!` or Not to `panic!`
- [ ] Ch 10 — Generic Types, Traits, and Lifetimes
  - [ ] Generic Data Types
  - [ ] Defining Shared Behavior with Traits
  - [ ] Validating References with Lifetimes
- [ ] Ch 11 — Writing Automated Tests
  - [ ] How to Write Tests
  - [ ] Controlling How Tests Are Run
  - [ ] Test Organization
- [ ] Ch 12 — An I/O Project: Building a Command Line Program
  - [ ] Accepting Command Line Arguments
  - [ ] Reading a File
  - [ ] Refactoring to Improve Modularity and Error Handling
  - [ ] Adding Functionality with Test Driven Development
  - [ ] Working with Environment Variables
  - [ ] Redirecting Errors to Standard Error
- [ ] Ch 13 — Functional Language Features: Iterators and Closures
  - [ ] Closures
  - [ ] Processing a Series of Items with Iterators
  - [ ] Improving Our I/O Project
  - [ ] Performance in Loops vs. Iterators
- [ ] Ch 14 — More about Cargo and Crates.io
  - [ ] Customizing Builds with Release Profiles
  - [ ] Publishing a Crate to Crates.io
  - [ ] Cargo Workspaces
  - [ ] Installing Binaries with `cargo install`
  - [ ] Extending Cargo with Custom Commands
- [ ] Ch 15 — Smart Pointers
  - [ ] Using `Box<T>` to Point to Data on the Heap
  - [ ] Treating Smart Pointers Like Regular References
  - [ ] Running Code on Cleanup with the `Drop` Trait
  - [ ] `Rc<T>`, the Reference Counted Smart Pointer
  - [ ] `RefCell<T>` and the Interior Mutability Pattern
  - [ ] Reference Cycles Can Leak Memory
- [ ] Ch 16 — Fearless Concurrency
  - [ ] Using Threads to Run Code Simultaneously
  - [ ] Transfer Data Between Threads with Message Passing
  - [ ] Shared-State Concurrency
  - [ ] Extensible Concurrency with `Send` and `Sync`
- [ ] Ch 17 — Fundamentals of Asynchronous Programming: Async, Await, Futures,
      and Streams
  - [ ] Futures and the Async Syntax
  - [ ] Applying Concurrency with Async
  - [ ] Working With Any Number of Futures
  - [ ] Streams: Futures in Sequence
  - [ ] A Closer Look at the Traits for Async
  - [ ] Futures, Tasks, and Threads
- [ ] Ch 18 — Object Oriented Programming Features
  - [ ] Characteristics of Object-Oriented Languages
  - [ ] Using Trait Objects to Abstract over Shared Behavior
  - [ ] Implementing an Object-Oriented Design Pattern
- [ ] Ch 19 — Patterns and Matching
  - [ ] All the Places Patterns Can Be Used
  - [ ] Refutability: Whether a Pattern Might Fail to Match
  - [ ] Pattern Syntax
- [ ] Ch 20 — Advanced Features
  - [ ] Unsafe Rust
  - [ ] Advanced Traits
  - [ ] Advanced Types
  - [ ] Advanced Functions and Closures
  - [ ] Macros
- [ ] Ch 21 — Final Project: Building a Multithreaded Web Server
  - [ ] Building a Single-Threaded Web Server
  - [ ] From Single-Threaded to Multithreaded Server
  - [ ] Graceful Shutdown and Cleanup
- [ ] Appendices
  - [ ] A — Keywords
  - [ ] B — Operators and Symbols
  - [ ] C — Derivable Traits
  - [ ] D — Useful Development Tools
  - [ ] E — Editions
  - [ ] F — Translations of the Book
  - [ ] G — How Rust is Made and "Nightly Rust"

## Coursera checklist — *Rust Programming* (Duke)

Labs live in `courses/coursera-<course>/<lab>/`. Book
cross-references are in parentheses. A lab is checked off only when its code,
its `REFLECTION.md` answers, and every challenge in `src/bin/` are done.

- [x] Course 1 — Rust Fundamentals (completed before this repo tracked
      courses; no labs committed)
  - [x] Installing Rust and Setting Up Your Text Editor (Book Ch 1)
  - [x] Rust Fundamentals (Book Ch 3-4)
  - [x] Using Structs, Types, and Enums (Book Ch 5-6)
  - [x] Applying Rust
- [ ] Course 2 — Data Engineering with Rust (current)
  - [ ] Rust Data Structures: Collections (Book Ch 8, DSA tier 1)
    - [x] `vector_fruit_salad` (lab, reflection, challenges 1-3)
  - [ ] Safety, Security and Concurrency with Rust (Book Ch 9, 16)
  - [ ] Rust Data Engineering Libraries and Tools
  - [ ] Designing Data Processing Systems in Rust
- [ ] Course 3 — Rust for DevOps
- [ ] Course 4 — Python and Rust with Linux Command Line Tools
- [ ] Course 5 — Rust for Large Language Model Operations (LLMOps)

## DSA track checklist

- [ ] Tier 1 — Linear structures and complexity (dynamic array, hash map,
      stack, queue, ring buffer)
  - [x] `dynamic_array`
  - [ ] stack, queue, ring buffer
  - [ ] hash map from scratch
- [ ] Tier 2 — Linked structures (singly list, doubly list, skip list)
- [ ] Tier 3 — Trees and heaps (BST, AVL, heap, trie, segment tree, k-d tree)
- [ ] Tier 4 — Graphs (BFS/DFS, topological sort, union-find, Dijkstra, A*, MST)
- [ ] Tier 5 — Algorithm paradigms (sorting, binary search, greedy,
      backtracking, DP)
- [ ] Tier 6 — Goal-aligned structures (spatial hashing, integral images, LRU,
      bloom filter)

## Concepts to review

- Borrowing rules and mutable references (`&mut` exclusivity).
- Move vs borrow: `println!` borrows its arguments, so "borrow of moved value"
  (`E0382`) really means the move already happened.
- Partial moves via struct update syntax (`..user1` moves only the fields not
  spelled out and not `Copy`); the source is then unusable as a whole but
  surviving fields still work.
- `Copy` is opt-in (`#[derive(Copy, Clone)]`), not a property of "primitive":
  `Point(i32, i32, i32)` moves unless derived. Design rule: small plain-data
  types get `Copy`; buffer-owning types (`Frame`, `Image`, `Matrix`) must not.
- `let...else`: the `else` block must diverge (type `!`, the never type) via
  `return`, `break`, `continue`, or `panic!`; the binding outlives the
  statement, so control must never continue past a failed match.
- `match` exhaustiveness is checked by the compiler, but it cannot detect two
  arms that return an identical value — a logic bug found by hand in
  `describe_state_quarter`.
- Privacy is per-item and defaults to private: a `pub struct` still has
  private fields (so `Breakfast` needs a `summer` constructor), but a `pub
  enum` makes every variant public. Design rule for CV: `Image` exposes
  `width()`/`height()` and keeps its pixel `Vec` private so the
  `len == w * h * channels` invariant can't be broken from outside.
- `use` idioms not exercised in code yet: `pub use` re-exports, `as`
  renaming, nested paths (`use std::{cmp, io}`), and glob `*`. Re-exports are
  how a future `vision` crate would present a flat public API over a deep
  module tree.
- `mod foo;` *declares* a module once (in the parent); `use` only creates a
  shortcut. Declaring the same file twice is a common mistake.
- Linked list costs: "insert in the middle" is O(n) total (p hops to get
  there), not O(1). The O(1) splice only wins when you already hold the node
  (LRU cache, cursor). `LinkedList::append` is O(1) (tail pointer) and
  `Vec::append` is O(m) (copies `other`'s elements). I first had these
  backwards (`linked_list_fruit_salad` Q2).
- Refutable vs. irrefutable patterns (introduced in Ch 6; deepened in Ch 19).
- Lifetimes (not yet covered; will matter for image buffers later).
- `usize` is unsigned: `0 - 1` panics in debug and wraps to `usize::MAX` in
  release. Bounds checks must do no arithmetic: write `i >= len`, not
  `i > len - 1` (underflow) or `i + 1 > len` (overflow at `usize::MAX`). The
  same bug hits `x - 1` at image borders in convolution.
- `Option::take` *moves* the value out and leaves `None`; it does not copy.
  That is how you move a non-`Copy` `T` out of `&mut` storage.
- Assigning to a field drops the old value at that line (`self.buf = new_buf`),
  even though the field is still in scope.
- Amortized O(1) is a promise about the total, not each call: one `push` can
  still be O(n). Pre-size with `with_capacity` in real-time loops.
- Sum of 0..n is n(n-1)/2 (pair forward + backward) → O(n²); a doubling
  geometric sum 1 + 2 + 4 + ... < 2n → O(n).
- Test-first habit: write the test, watch it fail, then fix. Skipped twice
  during `dynamic_array`; a test you never saw fail may not be able to fail.
- `read_line` keeps the trailing `\n`: always `trim()` before using or
  parsing input. `trim()` returns a borrowed `&str`; `.to_string()` after it
  allocates a copy you often don't need.
- `filter`'s predicate gets `&Self::Item` (so `&&str` after a `map` to `&str`),
  but `filter` *yields* the owned `Self::Item`. It borrows only so it still
  owns the item to pass on when the answer is `true`. (Misconception this
  session: thought `filter` yields references.) Method calls auto-deref
  through `&&str`; `Display` does too.
- `[T; N]` and `[T]` are distinct types. There is no inheritance; `&[T; N]`
  *coerces* to the fat pointer `&[T]` (ptr + len), and `Vec<T>` reaches slice
  methods via `Deref<Target = [T]>`. Write image/pixel functions over `&[T]`.
  (Misconception this session: "they extend the same slice type".)
- Method receivers drive `mut`: `shuffle(&mut self)` needs `let mut`,
  `choose(&self)` doesn't. Read the signature to know whether a call writes.
- `panic!` inside an `Err` arm is just `expect` with extra steps. Bad user
  input is recoverable: return early or fall back to a default (Ch 9.3).
  Open question: why does an arm ending in `return;` type-check as `usize`?
  (Never type `!`.)
- `Vec<T>` also implements `Extend<&T>` when `T: Copy`, so
  `extend(Vec<&&str>)` works on a `Vec<&str>` without `copied()`.
- `cargo test` shows only compiler warnings; clippy is separate (`cargo clippy
  -- -D warnings`). rust-analyzer now runs clippy on save.

## Next steps

1. **Commit `vector_fruit_salad` challenges 1-3** (`crs:` style). Then
   finish **Ch 8 exercises**: `pig_latin` (UTF-8: why `s[0]` is illegal, and
   `chars()` vs bytes; the same "index vs. data layout" issue as pixel
   strides) and `employees` (`HashMap<String, Vec<String>>`, the `entry` API,
   sorted output). That closes Ch 8.
2. **Ch 9 — Error Handling.** You already met its core question in challenge 3
   (panic vs. recoverable input). Read 9.2 with an eye on `?` and on returning
   `Result` from `main`; then retrofit `challenge_3` mentally.
3. **Goal-aligned side project after Ch 8** (unchanged): a grayscale
   `Image { width, height, pixels: Vec<u8> }` with a private buffer and a
   `histogram() -> [u32; 256]`, functions taking `&[u8]`. Later "build it by
   hand" target from the lab's `rand` use: Fisher-Yates `shuffle` and
   sampling without replacement over your own xorshift PRNG, which is exactly
   what RANSAC needs in Phase 4.
4. DSA Tier 1 continues after Ch 8: stack and queue on top of `DynArray`, then
   a ring buffer, then a hash map from scratch (after `employees`, so you have
   used `HashMap` first and then build one).
5. Start Phase 1 of `ROADMAP.md` (idiomatic Rust and tooling) once the book
   reaches Chapter 10.
