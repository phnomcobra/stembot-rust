//! In-memory nonce cache for replay-attack protection.
//!
//! Mirrors Python's `stembot/nonce.py`.
//!
//! Tracks nonces (e.g. the AES nonces used by [`crate::processor`]) that have
//! been seen within a rolling time window, so that a request replaying a
//! previously used nonce can be detected and rejected. Entries are evicted
//! lazily: each call sweeps the shared nonce map for nonces older than
//! [`NONCE_EXPIRATION_SECS`] and discards them before checking the incoming
//! nonce, so a nonce that reappears only after its prior entry has expired is
//! treated as new. Access to the shared map is serialized with a `Mutex` so
//! the cache is safe to use from multiple request-handling threads.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Rolling window, in seconds, within which a replayed nonce is rejected.
pub const NONCE_EXPIRATION_SECS: f64 = 300.0;

fn nonce_map() -> &'static Mutex<HashMap<Vec<u8>, f64>> {
    static NONCE_MAP: OnceLock<Mutex<HashMap<Vec<u8>, f64>>> = OnceLock::new();
    NONCE_MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// Check whether a nonce has already been used within the expiration window.
///
/// Sweeps the shared nonce map, discarding any nonce last seen more than
/// [`NONCE_EXPIRATION_SECS`] ago, and in the same pass checks whether
/// `nonce` matches any remaining (non-expired) entry. If a match is found,
/// `nonce` is a replay and is rejected. Otherwise, `nonce` is recorded with
/// the current time and accepted.
///
/// Mirrors `check_nonce(inp_nonce)`.
///
/// Returns `true` if `nonce` has not been used within the expiration window
/// (and has now been recorded as seen), `false` if it is a replay of a still
/// valid nonce.
pub fn check_nonce(nonce: &[u8]) -> bool {
    check_nonce_at(nonce, unix_now())
}

/// Core logic for [`check_nonce`], parameterized on the current time so tests
/// can exercise expiration deterministically without mocking the system clock.
fn check_nonce_at(nonce: &[u8], now: f64) -> bool {
    let mut map = nonce_map()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    map.retain(|_, create_time| now - *create_time <= NONCE_EXPIRATION_SECS);
    if map.contains_key(nonce) {
        return false;
    }
    map.insert(nonce.to_vec(), now);
    true
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicU64, Ordering};

    // Tests run concurrently and share the process-wide NONCE_MAP, so every
    // nonce used must be unique to avoid cross-test interference.
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_nonce(label: &str) -> Vec<u8> {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("{label}-{id}").into_bytes()
    }

    #[test]
    fn test_first_use_of_nonce_is_accepted() {
        let nonce = unique_nonce("first-use");
        assert!(check_nonce(&nonce));
    }

    #[test]
    fn test_first_use_records_the_nonce() {
        let nonce = unique_nonce("records");
        check_nonce(&nonce);
        assert!(nonce_map().lock().unwrap().contains_key(&nonce));
    }

    #[test]
    fn test_replayed_nonce_within_window_is_rejected() {
        let nonce = unique_nonce("replay");
        assert!(check_nonce(&nonce));
        assert!(!check_nonce(&nonce));
    }

    #[test]
    fn test_distinct_nonces_are_each_accepted() {
        let n1 = unique_nonce("distinct-1");
        let n2 = unique_nonce("distinct-2");
        assert!(check_nonce(&n1));
        assert!(check_nonce(&n2));
    }

    #[test]
    fn test_replay_exactly_at_expiration_boundary_is_still_rejected() {
        let nonce = unique_nonce("boundary");
        assert!(check_nonce_at(&nonce, 1000.0));
        assert!(!check_nonce_at(&nonce, 1000.0 + NONCE_EXPIRATION_SECS));
    }

    #[test]
    fn test_nonce_is_accepted_again_once_past_the_expiration_window() {
        let nonce = unique_nonce("past-window");
        assert!(check_nonce_at(&nonce, 1000.0));
        assert!(check_nonce_at(
            &nonce,
            1000.0 + NONCE_EXPIRATION_SECS + 0.001
        ));
    }

    #[test]
    fn test_expired_entries_are_purged_while_checking_a_different_nonce() {
        let n1 = unique_nonce("purge-1");
        let n2 = unique_nonce("purge-2");
        check_nonce_at(&n1, 1000.0);
        check_nonce_at(&n2, 1000.0 + NONCE_EXPIRATION_SECS + 1.0);

        let map = nonce_map().lock().unwrap();
        assert!(!map.contains_key(&n1));
        assert!(map.contains_key(&n2));
    }

    #[test]
    fn test_rejected_replay_does_not_refresh_the_recorded_time() {
        let nonce = unique_nonce("no-refresh");
        check_nonce_at(&nonce, 1000.0);
        assert!(!check_nonce_at(&nonce, 1100.0));

        let map = nonce_map().lock().unwrap();
        assert_eq!(map[&nonce], 1000.0);
    }

    #[test]
    fn test_concurrent_calls_with_the_same_nonce_accept_exactly_once() {
        let nonce = unique_nonce("concurrent");
        let thread_count = 8;
        let barrier = std::sync::Arc::new(Barrier::new(thread_count));

        let handles: Vec<_> = (0..thread_count)
            .map(|_| {
                let nonce = nonce.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    check_nonce(&nonce)
                })
            })
            .collect();

        let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();

        assert_eq!(results.iter().filter(|&&r| r).count(), 1);
        assert_eq!(results.iter().filter(|&&r| !r).count(), thread_count - 1);
    }
}
