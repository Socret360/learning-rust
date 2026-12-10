# Progress

Last updated: 2026-12-08
Book: *The Rust Programming Language*, 3rd edition (Rust 1.90+, edition 2024).
Course: Duke *Rust Programming* specialization (Coursera).

## Current position

- Reading: **Ch 8 — Common Collections**. All three sections' code-alongs
  are done in `collections` (Vec, String, HashMap; committed in `rpb: proj:
  collections`). Of the three end-of-chapter exercises, `median_mode` is done
  (sort a `&mut` slice, average the middle pair, mode via the `entry` API, both
  return `Option` for empty input; committed). `pig_latin` is done (committed
  in `rpb: proj: pig_latin`): first char via a `chars()` iterator, the rest via
  `as_str()`, so slicing stays on UTF-8 boundaries; `split_whitespace` + `map`
  + `join` per line; case-insensitive vowel check; empty word → empty string.
  `employees` is scaffolded only (TODO stub, not committed). Ch 8 closes when
  it is done.
- Coursera Course 2: `linked_list_fruit_salad` is complete (lab, reflection,
  and challenge 1 committed in `crs: proj: linked_list_fruit_salad`;
  challenges 2-3 done 2026-12-08). Challenge 2: a `LinkedList` can never
  give a `&[T]` (no contiguous memory), so `SliceRandom::choose` is out;
  used `IteratorRandom::choose` on `iter()` (O(n) time, O(1) space, borrows
  instead of consuming), with the empty case handled by `return` instead of
  `panic!`. Challenge 3: remove at index `k` via `split_off(k)` →
  `pop_front()` on the tail → `append`, O(min(k, n − k)); bounds check
  `num >= len` with no arithmetic; dropped a redundant `index == 0` branch
  after reading that std already makes `split_off(0)` and `append` onto an
  empty list O(1).
- Coursera Course 2: `vecdeque_fruit_salad` is complete (committed in
  `crs: proj: vecdeque_fruit_salad` and `crs: vecdeque_fruit_salad:
  challenges 2-3`). Lab: shuffle via a `Vec` round trip, then pin Pomegranate
  to the front and Fig, Cherry to the back. Reflection: VecDeque as a ring
  buffer (O(1) indexing via `(head + i) % cap`, contents may wrap into two
  slices), why `shuffle` needs one contiguous `[T]`, `make_contiguous`
  borrowing vs `From` moving, and why the pushes come after the shuffle.
  Challenge 1: `front <fruit>` / `back <fruit>` lines parsed with
  `split_once`, stored as owned `String`s. Challenge 2: `choose` on
  `make_contiguous()`. Challenge 3: pop from either end with a
  `print_salad(&VecDeque<String>)` helper, reporting an empty queue.
- Coursera Course 2: `vector_fruit_salad` is complete. Lab committed; all three
  `REFLECTION.md` answers recorded; challenges 1-3 done in `src/bin/`, clippy
  clean, and committed (`crs: vector_fruit_salad: challenges 1-3`). Challenge 1: comma-separated user input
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
  - [ ] Exercises: [x] median/mode, [x] Pig Latin, [ ] employees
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
    - [x] `vecdeque_fruit_salad` (lab, reflection, challenges 1-3)
    - [x] `linked_list_fruit_salad` (lab, reflection, challenges 1-3)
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

## Advent of Code checklist

Days live in `exercises/aoc_<year>_day_<NN>/`; each input is `input.txt`
(gitignored). Note the main technique each day used.

- [ ] 2026 (started 2026-12-04)
  - [ ] Day 01 (`aoc_2026_day_01`) — scaffolded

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
- `into_iter()` *moves* (consumes the collection), it does not copy. Using the
  list afterward is `E0382`. Moving a `&str` or a `Vec<u8>` moves a pointer
  and length, never the bytes. (Misconception in `linked_list_fruit_salad`
  challenge 2: "`into_iter().choose()` copies the elements".)
- Random access needs pointer arithmetic: `Vec` finds element `k` at
  `base + k * size_of::<T>()`, while a list follows `k` `next` pointers. Same
  formula as pixel `(y * width + x) * channels` in a flat image buffer.
- An underflowing subtraction only panics if it *runs*: `len() - 1` inside a
  `for` over an empty list is dead code (zero iterations). Moving it out of
  the loop, or into an error message, makes it live. (Misconception: said the
  loop would panic on an empty list.)
- `split_off(at)` returns `[at, len)`, so the element at `at` is the tail's
  head. First sketch used `split_off(k - 1)` (off by one, underflows at 0).
- Check that a special case is actually cheaper (std source or a benchmark)
  before adding it. The `index == 0` branch saved nothing and its message
  had already drifted (`removed` vs `removed:`).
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
  Resolved 2026-12-08: an arm ending in `return;` type-checks as any type
  because `return` has the never type `!`, which coerces to every type
  (control leaves before a value is needed). Same for `panic!`, `break`,
  `continue`, `loop {}` (Book Ch 20.3).
- `Vec<T>` also implements `Extend<&T>` when `T: Copy`, so
  `extend(Vec<&&str>)` works on a `Vec<&str>` without `copied()`.
- `cargo test` shows only compiler warnings; clippy is separate (`cargo clippy
  -- -D warnings`). rust-analyzer now runs clippy on save.
- Every collection can do every operation; the question is the cost. `Vec`
  *can* insert at the front (`insert(0, x)`), it just shifts all n elements,
  O(n). (Misconception in the VecDeque reflection: "a Vec can't push to the
  front".) A `VecDeque` writes at `head - 1` with wraparound, O(1).
- A ring buffer is one allocation, but its *contents* can wrap into two
  pieces (`as_slices`). Slice-only APIs like `shuffle` need
  `make_contiguous()` (borrows `&mut self`, may move elements, O(n)) or a
  `Vec::from` round trip (moves ownership twice). Same issue as a padded or
  cropped image whose rows aren't one contiguous `[u8]`.
- Each call to a function is a separate run. Calling `create_fruit_salad(n)`
  on its own line and again inside `println!` makes two independent salads,
  and the first is dropped at its `;` without ever being shown.
  (Misconception in `cli_salad`: thought the printed salad was "the shuffled
  version" from the first call.) Bind once (`let salad = ...`), then borrow.
  Same bug as capturing a frame twice: detect on one, draw on the other.
- A function can't return references to its own locals: `iter()` on a local
  `Vec` yields `&String`s that would dangle once the Vec drops at return
  (E0106, then E0515). Return owned data via `into_iter()`. `take(n)` stops
  silently at the end, while slicing `&v[..n]` panics.

## Next steps

1. **Commit `linked_list_fruit_salad` challenges 2-3** (tick both boxes in
   `REFLECTION.md` first). If Course 2 has another Collections lab, scaffold
   it with `/new-project courses/coursera-data-engineering-with-rust/<lab>`.
2. **Finish `employees`** (`HashMap<String, Vec<String>>`, the `entry` API,
   sorted output). That closes Ch 8 and unlocks the hash-map-from-scratch DSA
   step. Then **Ch 9 — Error Handling**: read 9.2 with an eye on `?` and on
   returning `Result` from `main`, then retrofit challenge 3's `match` +
   `return` input handling mentally.
3. **`dsa/ring_buffer`** (DSA Tier 1): you reasoned out `head` + wraparound
   in the VecDeque reflection; build it on `Box<[Option<T>]>` like
   `DynArray`, complexity table first. Stack and queue on `DynArray`, then a
   hash map from scratch after `employees`.

Later (unchanged): the grayscale `Image` + `histogram()` side project after
Ch 8, Fisher-Yates over your own xorshift PRNG (RANSAC prep), Phase 1 of
`ROADMAP.md` at Ch 10, and Advent of Code 2026 Day 01 when you have time
(open question: read `input.txt` at run time vs. embed at compile time).
