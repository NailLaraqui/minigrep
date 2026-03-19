# minigrep

A simplified command-line search tool built in Rust, inspired by the classic `grep` utility. This project is based on Chapter 12 of [*The Rust Programming Language*](https://rust-book.cs.brown.edu/ch12-00-an-io-project.html) — an end-to-end I/O project that consolidates core Rust concepts.

---

## Features

- Search for a string pattern inside a text file
- Case-sensitive search by default
- Case-insensitive search via environment variable (`IGNORE_CASE`)
- Prints matching lines to `stdout`
- Prints error messages to `stderr`

---

## Project Structure

```
minigrep/
├── Cargo.toml
└── src/
    ├── main.rs      # Entry point: parses args, handles errors, calls lib
    └── lib.rs       # Core logic: Config, run(), search(), search_case_insensitive()
```

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition 2021 or later)

### Installation

```bash
git clone https://github.com/your-username/minigrep.git
cd minigrep
cargo build --release
```

---

## Usage

```bash
cargo run -- <query> <file_path>
```

### Example

Given a file `poem.txt`:

```
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
How dreary to be somebody!
```

Run:

```bash
cargo run -- nobody poem.txt
```

Output:

```
I'm nobody! Who are you?
Are you nobody, too?
```

---

## Case-Insensitive Search

Set the `IGNORE_CASE` environment variable to perform a case-insensitive search.

```bash
# Linux / macOS
IGNORE_CASE=1 cargo run -- NOBODY poem.txt

# Windows PowerShell
$Env:IGNORE_CASE=1; cargo run -- NOBODY poem.txt
```

Output:

```
I'm nobody! Who are you?
Are you nobody, too?
```

---

## Redirecting Output

Since errors are written to `stderr` and results to `stdout`, you can redirect them independently:

```bash
# Save results to a file, errors still appear in the terminal
cargo run -- nobody poem.txt > results.txt

# Discard results, only see errors
cargo run -- nobody poem.txt > /dev/null
```

---

## Rust Concepts Covered

This project is a practical exercise that touches on:

| Concept | Where it appears |
|---|---|
| Modules & code organisation | `main.rs` / `lib.rs` split |
| `Vec<String>` & string slices | Parsing command-line arguments |
| `Result` & error propagation | `run()` return type, `?` operator |
| Structs | `Config` struct |
| Traits & lifetimes | `search<'a>()` signature |
| Unit tests | `#[cfg(test)]` module in `lib.rs` |
| Environment variables | `std::env::var("IGNORE_CASE")` |
| `stderr` vs `stdout` | `eprintln!` for error output |
| Closures & iterators | Refactoring in chapter 13 extension |

---

## Running Tests

```bash
cargo test
```

The test suite covers:

- `search()` returns only matching lines (case-sensitive)
- `search_case_insensitive()` returns matches regardless of case

---

## Reference

- 📖 [The Rust Programming Language — Chapter 12](https://rust-book.cs.brown.edu/ch12-00-an-io-project.html)
- 🔍 For a production-grade alternative, see [ripgrep](https://github.com/BurntSushi/ripgrep) by Andrew Gallant

---
