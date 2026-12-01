//! A tiny file cache for probes whose answer barely changes between runs.
//!
//! The point is startup time: walking `/var/lib/pacman/local` costs ~14 ms, and
//! a package count that is ten minutes stale is of no consequence to a fetch
//! output. Values are written to `$XDG_CACHE_HOME/hyprfetch/` and read back
//! while they are fresh enough.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Directory the cache files live in, creating it on first use.
fn directory() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".cache"))
                .unwrap_or_else(|| PathBuf::from(".cache"))
        });
    let dir = base.join("hyprfetch");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Read a cached value, returning it only if it is younger than `max_age`.
pub fn read(name: &str, max_age: Duration) -> Option<String> {
    let path = directory()?.join(name);
    let metadata = fs::metadata(&path).ok()?;
    let modified = metadata.modified().ok()?;
    let age = SystemTime::now().duration_since(modified).ok()?;
    if age > max_age {
        return None;
    }
    let value = fs::read_to_string(&path).ok()?;
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}

/// Store a value. A failed write is not an error: the probe just runs again
/// next time.
pub fn write(name: &str, value: &str) {
    if let Some(dir) = directory() {
        fs::write(dir.join(name), value).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_entry_reads_as_none() {
        // A name no other test uses, so a leftover file cannot fake a hit.
        assert!(read("test-missing-entry", Duration::from_secs(1)).is_none());
    }

    #[test]
    fn fresh_value_round_trips() {
        let name = "test-round-trip";
        write(name, "42");
        assert_eq!(read(name, Duration::from_secs(60)).as_deref(), Some("42"));
        // A zero-length value must not count as a hit.
        write(name, "   ");
        assert!(read(name, Duration::from_secs(60)).is_none());
    }

    #[test]
    fn stale_value_is_ignored() {
        let name = "test-stale";
        write(name, "7");
        assert!(
            read(name, Duration::from_nanos(1)).is_none(),
            "a value older than the window must not be served"
        );
    }
}
