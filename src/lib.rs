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
    /// Builds a [`Config`] by consuming an iterator of [`String`] arguments.
    ///
    /// This function accepts any type that implements `Iterator<Item = String>`,
    /// making it directly compatible with [`std::env::args`] — no intermediate
    /// `Vec` allocation is needed.
    ///
    /// The iterator is expected to follow the standard `argv` layout:
    ///
    /// ```text
    /// next()  →  program name  (consumed and discarded)
    /// next()  →  query string
    /// next()  →  file path
    /// ```
    ///
    /// Case-insensitive mode is activated automatically when the `IGNORE_CASE`
    /// environment variable is set (to any value).
    ///
    /// # Errors
    ///
    /// Returns `Err` if the iterator is exhausted before both the query and
    /// the file path have been read:
    ///
    /// | Missing item  | Error message                        |
    /// |---------------|--------------------------------------|
    /// | query string  | `"Didn't get a string query string"` |
    /// | file path     | `"Didn't get a file path"`           |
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
    /// let config = minigrep::Config::build(args.into_iter()).unwrap();
    /// assert_eq!(config.query, "hello");
    /// assert_eq!(config.file_path, "world.txt");
    /// ```
    ///
    /// ## Missing query
    ///
    /// ```
    /// let args = vec![String::from("minigrep")];
    /// let result = minigrep::Config::build(args.into_iter());
    /// assert!(result.is_err());
    /// ```
    ///
    /// ## Missing file path
    ///
    /// ```
    /// let args = vec![String::from("minigrep"), String::from("hello")];
    /// let result = minigrep::Config::build(args.into_iter());
    /// assert!(result.is_err());
    /// ```
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a string query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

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
/// Implemented as an iterator pipeline: [`str::lines`] splits the text into
/// lines, [`Iterator::filter`] retains only those containing `query`, and
/// [`Iterator::collect`] gathers them into a `Vec`. No intermediate
/// allocations are made — the returned slices borrow directly from `contents`.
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
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// Returns all lines in `contents` that contain `query`, ignoring letter case.
///
/// Implemented as an iterator pipeline: each line is lowercased on the fly
/// for comparison, but the original slice from `contents` is retained in the
/// output — so casing in the file is preserved in the results.
///
/// Note: [`query.as_str()`](String::as_str) is used instead of `&query` to
/// pass a `&str` to [`str::contains`], since `query` has been rebound as an
/// owned `String` after calling [`str::to_lowercase`].
///
/// # Arguments
///
/// * `query` — the string to search for (case is ignored).
/// * `contents` — the full text to search through.
///
/// # Returns
///
/// A `Vec` of string slices borrowed from `contents`, each being a line that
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
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();

    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(query.as_str()))
        .collect()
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
