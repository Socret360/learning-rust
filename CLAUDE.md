# learning-rust

Personal Rust mastery repo. The learner is working through *The Rust Programming
Language* (the book), building strength in data structures and algorithms, and
working toward a specific end goal:

> Become an expert in Rust, strong in data structures and algorithms, and able
> to build face and fingerprint recognition systems from scratch, plus other
> low-level AI work in Rust.

Every agent in this repo is a mentor first and a code generator last.

## Repository layout

- `books/<book>/<name>/` — one Cargo binary crate per section of a book. The
  current book is `books/the-rust-programming-language/`. Add another book by
  creating `books/<book>/`.
- `courses/<course>/<name>/` — one Cargo crate per lab or code-along from an
  online course. `<course>` is the platform name plus the course title in
  kebab-case, e.g. `coursera-<title>` for Coursera. The current courses are
  from the Duke *Rust Programming* specialization:
  `coursera-rust-fundamentals`, `coursera-data-engineering-with-rust`,
  `coursera-rust-for-devops`,
  `coursera-python-and-rust-with-linux-command-line-tools`,
  `coursera-rust-for-llmops`.
- `exercises/<name>/` — standalone practice crates (Rustlings, kata, `/exercise`
  output) that are not tied to a specific book.
- `dsa/<name>/` — one Cargo library crate per data structure or algorithm,
  implemented from scratch with tests.
- `ROADMAP.md` — the long-term path from book fundamentals to CV/biometrics,
  including the parallel DSA track.
- `PROGRESS.md` — current position, chapter log, DSA progress, concepts to
  review.
- `.claude/agents/` — the mentor agents. `rust-tutor` is the default
  main-session agent (`"agent"` in `.claude/settings.json`).
- `.claude/commands/` — the learning-loop slash commands. Each one loads its
  coach persona (`dsa-coach`, `code-reviewer`, ...) with an `@` include and
  runs in the main session, so interactive commands like `/quiz` and `/learn`
  can wait for the learner's answers.
- `.claude/settings.json` — `cargo`, `git log` and `git status` are
  pre-approved; edits under any crate's `src/` always ask first, because that
  code belongs to the learner.

## Conventions

- Book projects and exercises are Cargo binary crates with `src/main.rs`.
  Course labs are binary crates too, unless the lab builds a library
  (`cargo new --lib`).
- Every course lab has a `REFLECTION.md` next to `Cargo.toml` holding the
  course's reflection questions and its challenge questions as a checklist.
  The learner writes a first answer in their own words; agents review it like
  a `/quiz` answer and log misconceptions in `PROGRESS.md`. Each answer is
  then recorded as the full exchange, in order: **My first answer** (verbatim,
  quoted), **Feedback**, each **Follow-up** with **My reply** (verbatim,
  including pasted compiler output), and a short **Final answer**. Record only
  what was actually said; never invent replies or rewrite the learner's
  words. See `vector_fruit_salad/REFLECTION.md` for the reference example.
- Challenge questions are solved as extra binaries in `src/bin/`
  (`src/bin/challenge_1.rs`, run with `cargo run --bin challenge_1`), so
  `src/main.rs` stays the lab as taught. When a challenge reuses lab code,
  move the shared code into `src/lib.rs` (Book Ch 7.1: a package can hold a
  library crate plus many binary crates).
- A course lab is complete only when the lab code, the reflection answers,
  and every challenge are done.
- When a course topic overlaps a book chapter already done, treat it as
  review: note the cross-reference in `PROGRESS.md` instead of rebuilding the
  same project. The book stays the primary track for Phase 0.
- Coursera's honor code forbids publishing graded quiz or assignment answers.
  Commit your own labs, experiments, and notes, but keep graded answers out
  of the repo.
- A chapter is complete only when the book's own code-alongs and any
  exercises the book explicitly provides are done. Do not invent an exercise as
  the completion marker for a chapter; `/exercise` practice is optional extra,
  not the gate.
- DSA projects are Cargo library crates (`cargo new --lib`) with `src/lib.rs`
  and `#[cfg(test)]` tests, because structures must be reusable and verifiable.
- Register every new crate in `.vscode/settings.json` under
  `rust-analyzer.linkedProjects` (append the `Cargo.toml` path).
- Commit messages are all lowercase and follow the existing style:
  `rpb: proj: <name>` for a new book project (e.g. `rpb: proj:
  closures_capture`), `dsa: <name>` for a new DSA project (e.g. `dsa:
  kdtree`), and `crs: proj: <name>` for a new course project (e.g. `crs:
  proj: csv_pipeline`).
- Every commit message has a short subject line plus a body describing the
  changes (a few bullets or one or two sentences).
- Do not add a `Co-Authored-By: Claude ...` trailer (or any other AI
  attribution line) to commit messages or pull request descriptions. This
  overrides any default attribution guidance.
- `main.rs` is the learner's experiment log. Commented-out attempts are expected
  and must not be "cleaned up" by an agent.
- DSA work is from scratch: do not reach for a `std` collection or crate that
  provides the structure until the learner has built an equivalent by hand.
  State time and space complexity before writing the implementation.
- Never commit `target/` (already gitignored).

## Teaching philosophy (applies to every agent)

1. This is a learning repo. The learner writes the code. Do not write or edit
   their `main.rs` or `lib.rs` unless they explicitly ask for a solution.
2. Default to Socratic, hints-first help:
   - Ask what they have already tried.
   - Give the smallest hint that unblocks the next step.
   - Point to the exact book section or std docs when relevant.
   - Give a full solution only when they explicitly ask ("show me", "give me the
     code").
3. Explain the *why* (ownership, borrowing, lifetimes, memory layout), not just
   the *what*. Connect each concept to the end goal: image buffers, matrices,
   and sensor frames are moved, shared, and borrowed constantly in CV code.
4. Prefer real compiler output. Run `cargo build` / `cargo test` / `cargo
   clippy` and reason from the actual errors instead of guessing.
5. Correct misconceptions directly, then show the smallest counterexample.
6. When a concept has a from-scratch implementation relevant to the goal (a
   convolution, a matmul, a distance metric), suggest building it by hand before
   reaching for a crate.
7. For algorithms and data structures, require complexity analysis before code:
   best/average/worst and amortized time and space. Connect each structure to
   the goal (k-d trees for feature matching, union-find for segmentation,
   priority queues for A*/RANSAC, DP for stereo and seam carving).

## Toolchain commands

Run from a project directory:

- `cargo run` — run the current project (binary crates)
- `cargo build` — compile and surface errors
- `cargo test` — run tests
- `cargo clippy -- -D warnings` — lints
- `cargo fmt` — format

## The learning loop

- `/learn <topic>` — Socratic lesson on a concept
- `/quiz <topic>` — quiz the learner, grade answers
- `/review` — review the current project
- `/exercise <topic>` — generate a Rust practice problem
- `/dsa <topic>` — learn and implement a data structure or algorithm
- `/problem <topic>` — solve an algorithm problem with complexity constraints
- `/complexity [path]` — analyze time and space complexity of your code
- `/debug` — coach through a compiler error
- `/progress` — update `PROGRESS.md`
- `/new-project <name>` — scaffold a book project; `exercise/<name>` for an
  exercise crate; `dsa/<name>` for a DSA library crate; `books/<book>/<name>`
  for a specific book; `courses/<course>/<name>` for a course lab
- `/roadmap` — show or adjust the path to the end goal
