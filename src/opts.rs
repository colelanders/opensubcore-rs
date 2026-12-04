//! AI GENERATED SLOP PURELY USED FOR DEVELOPMENT
//! Tiny throwaway CLI option parser. No dependencies. Delete when no longer needed.
//!
//! ```ignore
//! mod opts;
//!
//! fn main() -> Result<(), opts::Error> {
//!     let mut args = opts::Args::from_env();
//!     let verbose = args.flag("-v", "--verbose");          // bool
//!     let out: Option<String> = args.opt("-o", "--out")?;  // optional value
//!     let n: usize = args.opt_or("-n", "--count", 10)?;    // value with default
//!     let name: String = args.req("", "--name")?;          // required value
//!     let files = args.finish()?;                          // leftover positionals
//!     Ok(())
//! }
//! ```
//!
//! Supports: `-o x`, `--out x`, `--out=x`, repeated options (last wins),
//! and `--` to end option parsing. Pass `""` to skip the short or long name.
//! `finish()` errors on any unrecognized `-x` / `--xyz`.

use std::fmt::{self, Display};
use std::str::FromStr;

pub struct Error(pub String);

impl fmt::Debug for Error {
    // Plain message, so `fn main() -> Result<(), Error>` prints cleanly.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}

pub struct Args {
    items: Vec<String>,
}

fn hit(a: &str, short: &str, long: &str) -> bool {
    (!short.is_empty() && a == short) || (!long.is_empty() && a == long)
}

impl Args {
    pub fn from_env() -> Self {
        Self::new(std::env::args().skip(1))
    }

    pub fn new<I, S>(it: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Args {
            items: it.into_iter().map(Into::into).collect(),
        }
    }

    /// Index of `--` (or len): nothing at or after it is treated as an option.
    fn end(&self) -> usize {
        self.items
            .iter()
            .position(|a| a == "--")
            .unwrap_or(self.items.len())
    }

    /// Boolean flag. True if present (any number of times).
    pub fn flag(&mut self, short: &str, long: &str) -> bool {
        let mut found = false;
        let mut i = 0;
        while i < self.end() {
            if hit(&self.items[i], short, long) {
                self.items.remove(i);
                found = true;
            } else {
                i += 1;
            }
        }
        found
    }

    /// Optional value: `-o x`, `--out x`, or `--out=x`. Last occurrence wins.
    pub fn opt<T>(&mut self, short: &str, long: &str) -> Result<Option<T>, Error>
    where
        T: FromStr,
        T::Err: Display,
    {
        let mut raw: Option<(String, String)> = None; // (name as typed, value)
        let mut i = 0;
        while i < self.end() {
            let a = self.items[i].clone();
            if hit(&a, short, long) {
                self.items.remove(i);
                if i >= self.end() {
                    return Err(Error(format!("missing value for {a}")));
                }
                let v = self.items.remove(i);
                raw = Some((a, v));
            } else if !long.is_empty() && a.strip_prefix(long).map_or(false, |r| r.starts_with('='))
            {
                self.items.remove(i);
                raw = Some((long.to_string(), a[long.len() + 1..].to_string()));
            } else {
                i += 1;
            }
        }
        match raw {
            None => Ok(None),
            Some((name, v)) => v
                .parse::<T>()
                .map(Some)
                .map_err(|e| Error(format!("bad value {v:?} for {name}: {e}"))),
        }
    }

    /// Value with a default.
    pub fn opt_or<T>(&mut self, short: &str, long: &str, default: T) -> Result<T, Error>
    where
        T: FromStr,
        T::Err: Display,
    {
        Ok(self.opt(short, long)?.unwrap_or(default))
    }

    /// Required value.
    pub fn req<T>(&mut self, short: &str, long: &str) -> Result<T, Error>
    where
        T: FromStr,
        T::Err: Display,
    {
        self.opt(short, long)?.ok_or_else(|| {
            let name = if long.is_empty() { short } else { long };
            Error(format!("missing required option {name}"))
        })
    }

    /// Call last. Returns leftover positionals; errors on unknown options.
    pub fn finish(self) -> Result<Vec<String>, Error> {
        let end = self.end();
        if let Some(bad) = self.items[..end]
            .iter()
            .find(|a| a.len() > 1 && a.starts_with('-'))
        {
            return Err(Error(format!("unknown option {bad}")));
        }
        let mut items = self.items;
        if end < items.len() {
            items.remove(end); // drop the `--`
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &str) -> Args {
        Args::new(s.split_whitespace())
    }

    #[test]
    fn basics() {
        let mut args = a("-v --out=x.txt -n 5 file1 file2");
        assert!(args.flag("-v", "--verbose"));
        assert!(!args.flag("-q", "--quiet"));
        assert_eq!(
            args.opt::<String>("-o", "--out").unwrap().as_deref(),
            Some("x.txt")
        );
        assert_eq!(args.opt_or("-n", "--count", 10usize).unwrap(), 5);
        assert_eq!(args.finish().unwrap(), ["file1", "file2"]);
    }

    #[test]
    fn defaults_and_required() {
        let mut args = a("pos");
        assert_eq!(args.opt_or("-n", "--count", 10usize).unwrap(), 10);
        assert!(args.req::<String>("", "--name").is_err());
    }

    #[test]
    fn errors() {
        assert!(a("-n").opt::<usize>("-n", "").is_err()); // missing value
        assert!(a("-n abc").opt::<usize>("-n", "").is_err()); // bad parse
        assert!(a("--wat").finish().is_err()); // unknown
    }

    #[test]
    fn double_dash_and_stdin() {
        let mut args = a("-v -- -x - y");
        assert!(args.flag("-v", ""));
        assert_eq!(args.finish().unwrap(), ["-x", "-", "y"]);
        assert_eq!(a("-").finish().unwrap(), ["-"]);
    }

    #[test]
    fn last_wins() {
        let mut args = a("-n 1 -n 2");
        assert_eq!(args.opt::<u8>("-n", "").unwrap(), Some(2));
    }
}
