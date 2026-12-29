//! Persistence storage for every frontend.
//!
//! The game persists stats, high scores, save games, custom
//! levels, ghost rivals, replays, and seed records under plain
//! file names (`stats.json`, `savegame.json`, …). Natively those
//! are files in the working directory, written atomically. On
//! the web page the same names map to `localStorage` keys, so
//! everything the CLI remembers across runs, the page remembers
//! across visits too.

use std::io;

/// Read a stored document by name, capped at `limit` bytes.
/// Returns `None` when absent or unreadable.
#[must_use]
pub fn read(name: &str, limit: u64) -> Option<String> {
    read_impl(name, limit)
}

/// Store a document by name, replacing any previous one.
///
/// # Errors
/// Returns the underlying write error, if any.
pub fn write(name: &str, content: &str) -> io::Result<()> {
    write_impl(name, content)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_impl(name: &str, limit: u64) -> Option<String> {
    use std::io::Read as _;
    let mut content = String::new();
    std::fs::File::open(name)
        .ok()?
        .take(limit)
        .read_to_string(&mut content)
        .ok()?;
    Some(content)
}

#[cfg(not(target_arch = "wasm32"))]
fn write_impl(name: &str, content: &str) -> io::Result<()> {
    use std::io::Write as _;
    // Atomic replace via a uniquely named sibling temp file, so a
    // crash mid-write never leaves a torn save behind.
    use rand::{Rng as _, SeedableRng as _};
    let suffix: u32 = rand::rngs::StdRng::from_entropy().r#gen();
    let tmp_path = format!("{name}.{suffix}.tmp");
    let mut options = std::fs::File::options();
    options.write(true).create_new(true);
    #[cfg(all(unix, feature = "cli"))]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let mut file = options.open(&tmp_path)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(tmp_path, name)
}

#[cfg(target_arch = "wasm32")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn read_impl(name: &str, limit: u64) -> Option<String> {
    let value = local_storage()?.get_item(&format!("ai-bullshit:{name}")).ok()??;
    if value.len() as u64 > limit {
        return None;
    }
    Some(value)
}

#[cfg(target_arch = "wasm32")]
fn write_impl(name: &str, content: &str) -> io::Result<()> {
    let storage = local_storage()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, "no localStorage"))?;
    storage
        .set_item(&format!("ai-bullshit:{name}"), content)
        .map_err(|_| io::Error::new(io::ErrorKind::StorageFull, "localStorage write failed"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trip_by_name() {
        let name = "storage_test_round_trip.json";
        let _ = std::fs::remove_file(name);
        assert_eq!(super::read(name, 1024), None);
        super::write(name, "{\"ok\":true}").unwrap();
        assert_eq!(super::read(name, 1024).as_deref(), Some("{\"ok\":true}"));
        let _ = std::fs::remove_file(name);
    }
}
