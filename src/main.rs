//! # minigrep — Entry Point
//!
//! This binary crate is the command-line entry point for `minigrep`.
//!
//! It is intentionally kept thin: its only responsibilities are to
//! pass the argument iterator to [`Config::build`] and invoke the core
//! logic via [`minigrep::run`]. All business logic lives in the library
//! crate (`lib.rs`).
//!
//! ## Usage
//!
//! ```bash
//! minigrep <query> <file_path>
//! ```
//!
//! | Argument    | Description                        |
//! |-------------|------------------------------------|
//! | `query`     | The string pattern to search for   |
//! | `file_path` | Path to the text file to search in |
//!
//! ## Environment variables
//!
//! | Variable      | Effect                                              |
//! |---------------|-----------------------------------------------------|
//! | `IGNORE_CASE` | If set (any value), enables case-insensitive search |
//!
//! ## Exit codes
//!
//! | Code | Meaning                         |
//! |------|---------------------------------|
//! | `0`  | Search completed successfully   |
//! | `1`  | Invalid arguments or I/O error  |

use minigrep::Config;
use std::{env, process};

/// Entry point for the `minigrep` command-line tool.
///
/// # Behaviour
///
/// 1. **Collects** all command-line arguments into a `Vec<String>` using
///    [`std::env::args`].
/// 2. **Parses** them into a [`Config`] via [`Config::build`].
///    If parsing fails (e.g. missing arguments), the error is printed to
///    `stderr` and the process exits with code `1`.
/// 3. **Runs** the search via [`minigrep::run`].
///    If the run fails (e.g. the file cannot be read), the error is printed
///    to `stderr` and the process exits with code `1`.
///
/// Successful output (matching lines) is written to `stdout`, which allows
/// the user to redirect results to a file while still seeing errors in the
/// terminal:
///
/// ```bash
/// minigrep nobody poem.txt > results.txt
/// ```
///
/// # Error handling
///
/// Both failure paths use [`eprintln!`] so that error messages are always
/// directed to `stderr`, keeping `stdout` clean for piping or redirection.
fn main() {
    // env::args() is passed directly — Config::build owns the iterator,
    // so no Vec<String> allocation is needed here.
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1)
    });

    if let Err(e) = minigrep::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
