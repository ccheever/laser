//! @ref LLP 0043.044.002#turnover — bounded hints for concurrent native misses.
use super::SunfishCache;
use std::fs::{self, File, TryLockError};
use std::time::{Duration, Instant};

// Explicitly release when compilation ends, including early returns.
// A concurrently starting subprocess may still hold a duplicate until exec.
pub(super) struct Slot(File);

impl Drop for Slot {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl SunfishCache {
    pub(super) fn object_slot(&self, key: &str) -> Option<Slot> {
        self.try_slot(key, Duration::from_millis(750))
    }

    fn try_slot(&self, key: &str, budget: Duration) -> Option<Slot> {
        // Two hexadecimal digits give 256 persistent lock files. Never
        // rename or unlink them. Only the label next to a lock is replaced.
        let dir = self.root.join("object-work");
        fs::create_dir_all(&dir).ok()?;
        let path = dir.join(key.get(..2)?);
        let label = path.with_extension("key");
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)
            .ok()?;
        match file.try_lock() {
            Ok(()) => {
                let owner = Slot(file);
                self.publish_trace(&label, key).ok()?;
                return Some(owner);
            }
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(_)) => return None,
        }

        // A crashed owner may have left a stale label. Even a match
        // permits only a bounded wait. Never queue retries after failure.
        let start = Instant::now();
        let mut delay = Duration::from_millis(1);
        while start.elapsed() < budget {
            let limit = match fs::read(&label) {
                Ok(bytes) if bytes == key.as_bytes() => budget,
                // An owner relabeling a reused slot can still have the
                // previous occupant's label. Recheck once after 1 ms.
                Ok(_) if delay == Duration::from_millis(1) => budget,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    budget.min(Duration::from_millis(32))
                }
                _ => break,
            };
            let Some(left) = limit.checked_sub(start.elapsed()) else {
                break;
            };
            std::thread::sleep(delay.min(left));
            match file.try_lock() {
                Ok(()) => {
                    drop(Slot(file));
                    break;
                }
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(_)) => break,
            }
            delay = (delay * 2).min(Duration::from_millis(8));
        }
        // Drop even an acquired lock. A waiter makes one ordinary cache
        // lookup and can compile independently if publication failed.
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_only_advises_one_bounded_wait() {
        let root = std::env::temp_dir().join(format!(
            "sunfish-work-{}-{}",
            std::process::id(),
            crate::now_nanos()
        ));
        let cache = SunfishCache::open_at(root.clone(), 1024).unwrap();
        let key = "ab".repeat(32);
        let other = format!("ab{}", "cd".repeat(31));
        let writer = cache.object_slot(&key).unwrap();
        assert!(cache.object_slot(&other).is_none());
        assert!(cache.try_slot(&key, Duration::ZERO).is_none());
        let wait = Duration::from_millis(12);
        let start = Instant::now();
        assert!(cache.try_slot(&key, wait).is_none());
        assert!(start.elapsed() >= wait);
        assert!(start.elapsed() < Duration::from_millis(600));
        let label = root.join("object-work/ab.key");
        assert_eq!(fs::read_to_string(&label).unwrap(), key);
        fs::remove_file(&label).unwrap();
        let start = Instant::now();
        assert!(cache.object_slot(&key).is_none());
        assert!((Duration::from_millis(32)..Duration::from_millis(600)).contains(&start.elapsed()));
        drop(writer);
        let next = cache.object_slot(&other).unwrap();
        assert_eq!(fs::read_to_string(&label).unwrap(), other);
        drop(next);
        fs::remove_file(&label).unwrap();
        fs::create_dir(&label).unwrap();
        assert!(cache.object_slot(&key).is_none());
        fs::remove_dir(&label).unwrap();
        assert!(cache.object_slot(&key).is_some());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn abandoned_publication() {
        use std::process::Command;
        let key = "cd".repeat(32);
        if let Some(dir) = std::env::var_os("LASER_TEST_EXIT_WRITER") {
            let cache = SunfishCache::open_at(dir.into(), 1024).unwrap();
            let phase = std::env::var("LASER_TEST_EXIT_PHASE").unwrap();
            let trace = cache.trace_path(&key);
            if phase == "before" {
                let file = File::options()
                    .read(true)
                    .write(true)
                    .open(cache.root.join("object-work/cd"))
                    .unwrap();
                file.try_lock().unwrap();
                std::process::exit(41);
            }
            let _owner = cache.object_slot(&key).unwrap();
            let (hash, _) = cache
                .put_blob(crate::CachePartition::Core, b"compiled")
                .unwrap();
            let line = format!("v5:{hash}:ir:1:3:1");
            if phase == "during" {
                cache
                    .write_staging_exclusive("trace", ".tmp", line.as_bytes())
                    .unwrap();
            } else {
                cache.publish_trace(&trace, &line).unwrap();
            }
            // Intentionally skip destructors in this test subprocess.
            std::process::exit(41);
        }
        let root = std::env::temp_dir().join(format!(
            "sunfish-abandon-{}-{}",
            std::process::id(),
            crate::now_nanos()
        ));
        let cache = SunfishCache::open_at(root.clone(), 1024).unwrap();
        let other = format!("cd{}", "12".repeat(31));
        for phase in ["before", "during", "after"] {
            // A previous occupant has already published its label.
            drop(cache.object_slot(&other).unwrap());
            let result = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "object_work::tests::abandoned_publication"])
                .env("LASER_TEST_EXIT_WRITER", &root)
                .env("LASER_TEST_EXIT_PHASE", phase)
                .status()
                .unwrap();
            assert_eq!(result.code(), Some(41));
            let _next = cache.object_slot(&key).unwrap();
            let trace = cache.trace_path(&key);
            assert!(cache.checked_object_hit(&trace, "ir", false).is_none());
            assert_eq!(
                cache.checked_object_hit(&trace, "ir", true).is_some(),
                phase == "after"
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    // Exercise address partitioning independently of the certificate gate.
    // The test supplies no approvals and never links the resulting object.
    #[test]
    fn simultaneous_certificate_variants_and_native_options_remain_separate() {
        use crate::{BuildPolicy, LeanCheckMask, Replayed};
        // Opt in only for this child. Never change the environment of
        // another test concurrently exercising the default behavior.
        if std::env::var_os("LASER_SHARE_NATIVE_BUILD").as_deref()
            != Some(std::ffi::OsStr::new("1"))
        {
            let result=std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "object_work::tests::simultaneous_certificate_variants_and_native_options_remain_separate"])
                .env("LASER_SHARE_NATIVE_BUILD","1").output().unwrap();
            assert!(
                result.status.success()
                    && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
                "{result:?}"
            );
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "sunfish-variants-{}-{}",
            std::process::id(),
            crate::now_nanos()
        ));
        let cache = SunfishCache::open_at(root.clone(), 1024 * 1024).unwrap();
        let module =
            laser_ir::elaborate_source("variants", "pub fn identity(in x:u32) -> u32 { return x }");
        assert!(!module.has_errors());
        let build = |certify_ok, force_all_checks, prefix: &str, width| {
            let mut module = module.clone();
            module.pointer_width = width;
            let replay = Replayed {
                module: &module,
                deps: &[],
                lsri_hash: "test".into(),
                mask: LeanCheckMask {
                    fn_masks: vec![],
                    total_sites: 0,
                    approved_sites: 0,
                },
                certify_ok,
            };
            let policy = BuildPolicy {
                force_all_checks,
                ..Default::default()
            };
            cache
                .replayed_object(replay, "-O3", false, policy, false, prefix)
                .unwrap()
                .0
        };
        std::thread::scope(|s| {
            let a = s.spawn(|| build(true, false, "", None));
            let b = build(false, false, "", None);
            let a = a.join().unwrap();
            assert!(a.certify_ok && !b.certify_ok && !a.cache_hit && !b.cache_hit);
        });
        assert!(root.join("object-work").is_dir());
        let width_key = |width| {
            let mut copy = module.clone();
            copy.pointer_width = Some(width);
            SunfishCache::compute_normalized_ir_hash(&copy, &[])
        };
        assert_ne!(
            width_key(laser_ir::PointerWidth::W32),
            width_key(laser_ir::PointerWidth::W64)
        );
        for bit in [true, false] {
            let hit = build(bit, false, "", None);
            assert!(hit.cache_hit && hit.certify_ok == bit);
        }
        for expected in [false, true] {
            assert_eq!(build(true, true, "", None).cache_hit, expected);
            assert_eq!(build(true, false, "other_", None).cache_hit, expected);
            let width = if usize::BITS == 64 {
                laser_ir::PointerWidth::W64
            } else {
                laser_ir::PointerWidth::W32
            };
            assert_eq!(build(true, false, "", Some(width)).cache_hit, expected);
        }
        fs::remove_dir_all(root).unwrap();
    }
}
