# linked_list_fruit_salad — reflection

Course: Data Engineering with Rust · Module: Rust Data Structures: Collections

## Reflection questions

Each answer is the back-and-forth with my mentor: my first answer, the
feedback, any follow-up questions and my replies, then the final answer.

### 1. What is a LinkedList in Rust and how is it different from a Vector or a VecDeque?

Before this answer, the mentor and I worked through why a `LinkedList` can
never hand out a `&mut [T]` (no contiguous block), what the `Vec` round trip
costs (1 buffer allocation + n node frees, then n node allocations + 1 buffer
free), and why a linked list is a terrible pixel buffer (neighbor lookups
traverse the list, every hop is a likely cache miss).

**My first answer**

> a linked list is a collection data structure that stores elements of the
> collection on the heap as nodes. Each node has stores the value and a
> pointer to the next node. The address of the first node is stored on the
> stack. It is different from the a vec and vecdeque in that its elements are
> not stored in one contiguous memory block and therefore when wanting to
> access an element value, a traversal starting from the first node of the
> linked list is needed until reaching the target node.

**Feedback:** the core is right: separate heap nodes, no contiguous block,
so reaching element i means following pointers, O(n), where `Vec` and
`VecDeque` compute an address in O(1). Two corrections. First, Rust's
`LinkedList` is *doubly* linked: each node holds the value plus a `next`
**and** a `prev` pointer (the comment at the top of `main.rs` says so). What
you described is a singly linked list. Second, "the address of the first
node is on the stack" is only true here because `fruit` is a local variable.
The `LinkedList` value itself is a small struct (`head`, `tail`, `len`),
like `Vec`'s (`ptr`, `cap`, `len`), and it lives wherever its owner puts it:
on the stack for a local, on the heap inside a `Box` or a `Vec`.

**Follow-up:** the lab calls `fruit.push_back("Fig")`. If the list only
knew the address of its first node, what would `push_back` cost? What does
the list have to store to make it O(1)?

**My reply:** it would be O(n), it needs to store the tail pointer

**Feedback:** correct. With only `head`, `push_back` must walk all n nodes
to find the last one; storing `tail` makes it one pointer write.

**Follow-up:** with `head` and `tail` but only `next` pointers, `pop_back`
is still O(n). Why? And which pointer in each node fixes it?

**My reply:** because it needs the previous node, the prev pointer fixes it

**Feedback:** correct. After removing the tail, the list must make the
second-to-last node the new `tail`, and with only `next` pointers the only
way to find it is to walk from `head`. A `prev` pointer makes it
`tail = old_tail.prev`, O(1). That is why `std`'s list is doubly linked: it
buys O(1) at both ends, at the cost of two pointers (16 bytes on 64-bit) per
node.

**Final answer**

Rust's `LinkedList` is a doubly linked list: every element lives in its own
heap node with a `next` and a `prev` pointer, and the list itself is a small
struct holding `head`, `tail`, and `len`. `head`/`tail` plus `prev` give O(1)
push and pop at both ends. Unlike `Vec` and `VecDeque`, which keep elements in
one contiguous buffer and compute any element's address in O(1), a linked
list has no contiguous block: reaching element i means following i pointers,
O(n), each hop a likely cache miss, and it can never hand out a `&[T]` slice.
It also pays one allocation and two pointers of overhead per element.

### 2. In what situations might you prefer to use a LinkedList over other data structures?

**My first answer**

> the situation where we might want to use a linked list instead of a vec or
> vecdeque is when we insert elements in the middle. let say we have a linked
> list a -> b -> c, if we want to insert d in between b and c, the operation
> is to first traverse from the start (a) until we find b, then from there we
> point b (p operations depending on where b is) to the new element d and
> point d to c (2 operations) and no copy of those existing elements is
> needed. For a vec and vecdeque, copies of exisiting elements will need to be
> done to make adjust the memory buffer to accomodate the new element.

**Feedback:** the splice itself is O(1) and moves no elements, but two
corrections. First, `std`'s list is doubly linked, so the splice is 4 pointer
writes (`b.next`, `d.prev`, `d.next`, `c.prev`), not 2. Second, and more
important, count the total cost. Inserting at position p costs the list p
pointer hops (each a likely cache miss) plus O(1). It costs a `Vec` O(1) to
find the spot plus a shift of n − p elements. Both are O(n), and the `Vec`
usually wins in practice because its shift is one `memmove` over contiguous
memory. A `Vec` insert also copies the whole buffer only when capacity is
full; normally it just shifts the tail. So "insert in the middle" alone is not
a reason to pick a linked list. The O(1) splice only pays off when you
already hold the position, so the traversal is free.

**Follow-up:** describe a situation where you are already standing at a node
when you decide to insert or remove. Hint: `Vec::push` is amortized O(1), but
what is its worst case, and why might a system processing camera frames in
real time care?

**My reply:** worst case push is O(n) when it reallocates

**Feedback:** correct: a full buffer means allocate and copy all n elements.
That is a second real reason to pick a linked list: `push_back` never moves
existing elements, so its worst case is bounded (one node allocation plus a
few pointer writes). At 30 fps there are about 33 ms per frame, and a
reallocation spike can miss the deadline even when the average is fine. But
`Vec::with_capacity(n)` or a fixed-size `VecDeque` ring buffer usually solves
that more cheaply. The first part of the question, being already at a node,
was still open.

**Follow-up:** compare `LinkedList::append` with `Vec::append`: what does each
cost to join two collections, and why? And think of an LRU cache where a
`HashMap` maps each key straight to its node: when a key is accessed and
must move to the front, what does finding the node cost, and what does moving
it cost?

**My reply:**

> - LinkedList::append costs O(n) while Vec::append is O(1) because to append
>   to a linked list, we first need to traverse until the end of the element
>   while in a vec, it is just arithmetic to find the position to append to.
>
> - finding the node is O(1) and moving it also costs O(1)

**Feedback:** the LRU answer is correct: the map gives the node in O(1), and
unlinking plus relinking at the head is O(1), while moving index i to the
front of a `Vec` shifts i elements, O(n). Rust-specific catch: `std`'s
`LinkedList` has no node handle (its cursor API is nightly-only), so real
Rust LRU caches use raw pointers or an arena (`Vec<Node>` with `usize`
`prev`/`next` indices). The append answer is backwards. The list stores a
`tail` pointer (my own Q1 answer), so `append` links `self.tail` to
`other.head` and updates `tail` and `len`: O(1) regardless of length. The
docs say "This operation should compute in O(1) time and O(1) memory."

**Follow-up:** finding the end of a `Vec` is O(1) arithmetic, but where do
the elements of `other` physically sit before the call, and where must they
end up after, given that a `Vec` must stay one contiguous block?

**My reply:** they're in other's buffer, so all m get copied over

**Feedback:** correct. `Vec::append` is O(m), plus an O(n) reallocation of
`self` if it lacks spare capacity. Joining linked lists only rewires
pointers; no node moves.

**Final answer**

> we might want to use a linked list over other data structures when we
> already has reference to the current node and we want to insert a new
> element in between that element and its neighbour.

Consolidated: a linked list wins when (1) you already hold the position (a
cursor, or an LRU-style map pointing straight to the node), so
insert/remove/move is a true O(1) splice; (2) you split or join whole lists
(`append`, `split_off`) without copying elements; (3) you need a bounded
worst case per push with no reallocation spikes, though a preallocated `Vec`
or `VecDeque` often covers that more cheaply. It loses for "insert at index
p" when you must walk there first, and for indexing, slices, and
cache-friendly scans: almost all CV code.

### 3. Why is there a need to convert the LinkedList to a Vec and then back to LinkedList in this program?

**My first answer**

> because shuffle needs a contiguous &mut [T] slice

**Feedback:** correct, and that is the core. To be precise, `shuffle` comes
from the `rand::seq::SliceRandom` trait, which is implemented for `[T]`, and
it takes `&mut self`, which means a `&mut [T]`. A `LinkedList`'s nodes are
scattered across the heap, so there is no single block it could lend out as a
slice. The `Vec` round trip gives `shuffle` one contiguous buffer to work on.

**Follow-up:** suppose you skipped the round trip and wrote your own shuffle
directly on the list. Fisher–Yates walks i from the end down to 1 and swaps
element `i` with a random element `j ≤ i`. What does each swap cost on a
linked list, what does that make the whole shuffle, and how does that compare
with the round trip?

**My reply:** each swap is O(n) so shuffle becomes O(n²)

**Feedback:** correct. Each swap has to walk to nodes `i` and `j`, which is
O(n) hops (all likely cache misses), so the shuffle is O(n²). The round trip
is O(n) time: collect, shuffle, collect back. Its price is O(n) temporary
memory plus n node frees and n node allocations. Trading that memory for O(n)
instead of O(n²) is the right call. It is also the general pattern for any
algorithm that needs random access: copy into a contiguous buffer, run it
there, then convert back, as CV code does when it gathers detections or
points into a `Vec` or matrix before index-heavy work.

**Final answer**

> shuffle needs a contiguous slice, so we convert to vec and back

Consolidated: `SliceRandom::shuffle` is defined on `[T]` and needs a
`&mut [T]`, which a `LinkedList` cannot provide because its nodes are not
contiguous. Shuffling the list in place would cost O(n²) (each Fisher–Yates
swap walks the list), so the program pays O(n) time and O(n) temporary memory
to round-trip through a `Vec` and shuffle in O(n).

## Challenge questions

Each challenge is a binary in `src/bin/`; run with
`cargo run --bin challenge_<n>`.

- [x] 1. Modify the program to allow the user to add fruits at any position
      in the LinkedList after shuffling. → `src/bin/challenge_1.rs`
- [x] 2. The `SliceRandom` trait provides a method
      `choose(&self, rng: &R) -> Option<&T>`. Use it to select a random fruit
      from the salad. → `src/bin/challenge_2.rs`
- [x] 3. Adjust the program to remove a fruit from any position in the
      LinkedList, displaying the name of the removed fruit and the state of
      the list afterwards. → `src/bin/challenge_3.rs`
