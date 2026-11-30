---
description: Scaffold a book project, course lab, exercise, or DSA library crate and register it.
argument-hint: <name> | exercise/<name> | dsa/<name> | books/<book>/<name> | courses/<course>/<name>
---

Scaffold a new project: $ARGUMENTS

The default book is `books/the-rust-programming-language`.

Always pass `--vcs none` to `cargo new`: this repo is already the git repo,
and cargo can otherwise `git init` a nested repo (it did when `courses/` did
not exist yet).

Choose the target by the argument prefix:

- `dsa/<name>` — a DSA library crate:
  1. Run `cargo new --lib dsa/<name>`.
  2. Append `dsa/<name>/Cargo.toml` to `rust-analyzer.linkedProjects` in
     `.vscode/settings.json`.
  3. Add a `#[cfg(test)] mod tests` block to `src/lib.rs` with one failing
     placeholder test, plus a `// TODO:` comment naming the structure or
     algorithm. Do not write the implementation.
- `exercise/<name>` — a standalone practice binary crate:
  1. Run `cargo new exercises/<name>`.
  2. Append `exercises/<name>/Cargo.toml` to `rust-analyzer.linkedProjects`.
  3. Leave `src/main.rs` as the default hello world plus a `// TODO:` comment
     naming the exercise. Do not write the solution.
- `books/<book>/<name>` — a project for a specific book:
  1. Run `cargo new books/<book>/<name>`.
  2. Append `books/<book>/<name>/Cargo.toml` to `rust-analyzer.linkedProjects`.
  3. Leave `src/main.rs` as the default hello world plus a `// TODO:` comment
     naming the section. Do not write learner code.
- `courses/<course>/<name>` — a lab for an online course. `<course>` is the
  platform name plus the course title in kebab-case; for Coursera that is
  `coursera-<title>` (`coursera-rust-fundamentals`,
  `coursera-data-engineering-with-rust`, `coursera-rust-for-devops`,
  `coursera-python-and-rust-with-linux-command-line-tools`,
  `coursera-rust-for-llmops`). If the learner leaves off the prefix or types a
  different spelling of a known course, use the full name and say so (e.g.
  `courses/data-engineering-with-rust/csv_pipeline` →
  `courses/coursera-data-engineering-with-rust/csv_pipeline`):
  1. Run `cargo new` at that path (add `--lib` if the lab builds a library).
  2. Append its `Cargo.toml` path to `rust-analyzer.linkedProjects`.
  3. Leave `src/main.rs` (or `src/lib.rs`) as the default plus a `// TODO:`
     comment naming the course module and lab. Do not write learner code.
  4. Create `REFLECTION.md` next to `Cargo.toml` from this template (fill in
     the course, module, and lab; leave questions and answers for the
     learner):

     ```markdown
     # <name> — reflection

     Course: <course title> · Module: <module title>

     ## Reflection questions

     Each answer is the back-and-forth with my mentor: my first answer, the
     feedback, any follow-up questions and my replies, then the final answer.

     ### 1. <question>

     **My first answer**

     > <answer in your own words>

     **Feedback:** <filled in after review>

     **Follow-up:** <question, if any; repeat with each reply>

     **My reply:** <verbatim>

     **Final answer**

     <short consolidated answer>

     ## Challenge questions

     Each challenge is a binary in `src/bin/`; run with
     `cargo run --bin challenge_<n>`.

     - [ ] 1. <question> → `src/bin/challenge_1.rs`
     ```

  5. Create an empty `src/bin/` with a `.gitkeep` so challenges have a home.
     Do not write any challenge code.
- anything else (a bare `<name>`) — a project for the current book,
  `books/the-rust-programming-language`:
  1. Run `cargo new books/the-rust-programming-language/<name>`.
  2. Append `books/the-rust-programming-language/<name>/Cargo.toml` to
     `rust-analyzer.linkedProjects`.
  3. Leave `src/main.rs` as the default hello world plus a `// TODO:` comment
     naming the book section. Do not write learner code.

In every case, show what changed and remind the learner to restart
rust-analyzer.
