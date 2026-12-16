//! Hashes of what fixed inputs make, kept in a file and compared by tests, so a change to them
//! is seen. `UPDATE_GOLDEN=1` rewrites a file.

use std::collections::BTreeMap;
use std::path::Path;

/// FNV-1a: stable across Rust versions, unlike the standard hasher.
pub(crate) fn fnv(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

/// Checks `found` against the golden file at `path`, or rewrites it under `UPDATE_GOLDEN=1`.
pub(crate) fn check_golden(path: &Path, found: &BTreeMap<String, u64>) {
    let text: String = found.iter().map(|(key, hash)| format!("{key} {hash:016x}\n")).collect();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(path, text).unwrap();
        return;
    }
    let saved = std::fs::read_to_string(path).unwrap_or_default();
    let saved: BTreeMap<_, _> = saved
        .lines()
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(key, hash)| (key.to_owned(), hash.to_owned()))
        .collect();
    let mut changed = vec![];
    for (key, hash) in found {
        match saved.get(key) {
            Some(old) if *old == format!("{hash:016x}") => {}
            Some(old) => changed.push(format!("{key}: {old} -> {hash:016x}")),
            None => changed.push(format!("{key}: not in {}", path.display())),
        }
    }
    changed.extend(
        saved
            .keys()
            .filter(|key| !found.contains_key(*key))
            .map(|key| format!("{key}: gone")),
    );
    assert!(
        changed.is_empty(),
        "{} changed; if meant, rerun with UPDATE_GOLDEN=1 and note it in the changelog:\n{}",
        path.display(),
        changed.join("\n")
    );
}
