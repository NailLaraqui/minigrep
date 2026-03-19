//! # minigrep
//!
//! `minigrep` is a minimal command-line search tool that scans a text file
//! for lines matching a given query string — a simplified reimplementation of
//! the classic Unix `grep` utility.
//!
//! ## Quick start
//!
//! ```bash
//! cargo run -- <query> <file_path>
//! ```
//!
//! To enable case-insensitive matching, set the `IGNORE_CASE` environment variable:
//!
//! ```bash
//! IGNORE_CASE=1 cargo run -- rust poem.txt
//! ```
//!
//! ## Architecture
//!
//! The public API is split across two entry points:
//!
//! - [`Config`] — parses and holds the program's configuration.
//! - [`run`] — executes the search using a [`Config`] and prints results.
//!
//! The search logic itself is exposed through two standalone functions:
//! [`search`] (case-sensitive) and [`search_case_insensitive`].

use std::error::Error;
use std::{env, fs};

/// Holds the configuration required to run a `minigrep` search.
///
/// A `Config` is constructed from command-line arguments via [`Config::build`].
/// It captures the search query, the path to the file to search, and whether
/// the search should be case-insensitive.
///
/// # Fields
///
/// - `query` — the string pattern to look for in the file.
/// - `file_path` — the path to the text file to search.
/// - `ignore_case` — when `true`, matching is case-insensitive.
///   Controlled by the `IGNORE_CASE` environment variable.
///
/// # Example
///
/// ```
/// use std::env;
///
/// // Simulate: minigrep needle haystack.txt
/// let args = vec![
///     String::from("minigrep"),
///     String::from("needle"),
///     String::from("haystack.txt"),
/// ];
///
/// let config = minigrep::Config::build(&args).unwrap();
/// assert_eq!(config.query, "needle");
/// assert_eq!(config.file_path, "haystack.txt");
/// ```
pub struct Config {
    /// The string pattern to search for.
    pub query: String,

    /// The path to the file in which to search.
    pub file_path: String,

    /// Whether the search should ignore letter case.
    ///
    /// Set to `true` when the `IGNORE_CASE` environment variable is present,
    /// regardless of its value.
    pub ignore_case: bool,
}

impl Config {
    /// Builds a [`Config`] from a slice of command-line argument strings.
    ///
    /// The expected argument layout is:
    ///
    /// ```text
    /// args[0]  →  program name  (ignored)
    /// args[1]  →  query string
    /// args[2]  →  file path
    /// ```
    ///
    /// Case-insensitive mode is activated automatically when the `IGNORE_CASE`
    /// environment variable is set (to any value).
    ///
    /// # Errors
    ///
    /// Returns `Err("not enough arguments")` if fewer than three arguments are
    /// provided (i.e. the query or the file path is missing).
    ///
    /// # Examples
    ///
    /// ## Successful build
    ///
    /// ```
    /// let args = vec![
    ///     String::from("minigrep"),
    ///     String::from("hello"),
    ///     String::from("world.txt"),
    /// ];
    ///
    /// let config = minigrep::Config::build(&args).unwrap();
    /// assert_eq!(config.query, "hello");
    /// assert_eq!(config.file_path, "world.txt");
    /// ```
    ///
    /// ## Missing arguments
    ///
    /// ```
    /// let args = vec![String::from("minigrep")];
    /// let result = minigrep::Config::build(&args);
    /// assert_eq!(result, Err("not enough arguments"));
    /// ```
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

/// Runs the `minigrep` search described by `config`.
///
/// This function:
/// 1. Reads the entire file at `config.file_path` into memory.
/// 2. Delegates to [`search`] or [`search_case_insensitive`] depending on
///    `config.ignore_case`.
/// 3. Prints each matching line to standard output.
///
/// Error messages should be written to `stderr` by the caller (see `main.rs`).
///
/// # Errors
///
/// Returns a boxed [`Error`] if the file cannot be read (e.g. the path does
/// not exist or the process lacks read permissions).
///
/// # Example
///
/// ```no_run
/// use minigrep::Config;
///
/// let args = vec![
///     String::from("minigrep"),
///     String::from("Rust"),
///     String::from("poem.txt"),
/// ];
///
/// let config = Config::build(&args).unwrap();
/// if let Err(e) = minigrep::run(config) {
///     eprintln!("Application error: {e}");
/// }
/// ```
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}

/// Returns all lines in `contents` that contain `query` (case-sensitive).
///
/// The returned slice elements borrow from `contents`, so their lifetime is
/// tied to it — no extra allocations are made.
///
/// # Arguments
///
/// * `query` — the string to search for.
/// * `contents` — the full text to search through, typically a file's content.
///
/// # Returns
///
/// A `Vec` of string slices, each being a line from `contents` that includes
/// `query` as a substring. The order matches the order of lines in `contents`.
/// Returns an empty `Vec` if no lines match.
///
/// # Examples
///
/// ```
/// let query = "duct";
/// let contents = "Rust:\nsafe, fast, productive.\nPick three.\nDuct tape.";
///
/// assert_eq!(
///     vec!["safe, fast, productive."],
///     minigrep::search(query, contents)
/// );
/// ```
///
/// Lines that match only due to different casing are **not** included:
///
/// ```
/// let query = "duct";
/// let contents = "Duct tape.\nproductive.";
///
/// // "Duct tape." does not match because 'D' != 'd'
/// assert_eq!(vec!["productive."], minigrep::search(query, contents));
/// ```
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

/// Returns all lines in `content` that contain `query`, ignoring letter case.
///
/// Both the query and each line are lowercased before comparison, so the
/// search is fully case-insensitive. The returned slices still reflect the
/// **original** casing present in `content`.
///
/// # Arguments
///
/// * `query` — the string to search for (case is ignored).
/// * `content` — the full text to search through.
///
/// # Returns
///
/// A `Vec` of string slices borrowed from `content`, each being a line that
/// matches `query` regardless of case. Returns an empty `Vec` if no lines match.
///
/// # Examples
///
/// ```
/// let query = "rUsT";
/// let contents = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";
///
/// assert_eq!(
///     vec!["Rust:", "Trust me."],
///     minigrep::search_case_insensitive(query, contents)
/// );
/// ```
pub fn search_case_insensitive<'a>(query: &str, content: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in content.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
