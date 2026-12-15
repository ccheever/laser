//! Native objects for freshly checked mixed executables.
//! @ref LLP 0034.002#mixed-executable-object-reuse — the optional local
//! cache holds object bytes only. The caller owns verification and sealing.

use super::{CachePartition::Core, SunfishCache, blake3_hex, program};
use laser_emit_c::{LASER_RT_H, cc_driver::bridge_compile_inputs, compile_c_to_object};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Unit {
    output: PathBuf,
    body: String,
    runtime: bool,
}

impl Unit {
    pub fn new(output: PathBuf, source: String) -> Self {
        // Share the large constant prefix across queued modules.
        let (runtime, body) = match source.strip_prefix(LASER_RT_H) {
            Some(body) => (true, body.to_owned()),
            None => (false, source),
        };
        Self {
            output,
            body,
            runtime,
        }
    }

    fn eligible(&self) -> bool {
        self.runtime
            && !self.body.contains(['#', '\\'])
            && ![
                "%:",
                "??",
                "__FILE",
                "__BASE_FILE",
                "__DATE__",
                "__TIME",
                "__has_",
                "_Pragma",
            ]
            .iter()
            .any(|s| self.body.contains(s))
    }

    fn build(self, opt: &str, reuse: Option<&Reuse>) -> Result<bool, String> {
        let entry = reuse
            .filter(|_| self.eligible())
            .map(|cache| (cache, cache.key(&self.body)));
        if let Some((cache, key)) = &entry
            && let Some(bytes) = cache.read(key)
        {
            // Copy the exact bytes we verified. Eviction and repair of the
            // shared blob cannot change the input to the archiver.
            fs::write(&self.output, bytes).map_err(|e| format!("stage native object: {e}"))?;
            return Ok(true);
        }
        let source = if self.runtime {
            LASER_RT_H.to_owned() + &self.body
        } else {
            self.body
        };
        compile_c_to_object(&source, &self.output, opt, false)?;
        if let Some((cache, key)) = entry {
            cache.store(&key, &self.output);
        }
        Ok(false)
    }
}

struct Reuse {
    cache: SunfishCache,
    prefix: String,
}

impl Reuse {
    fn open(opt: &str) -> Option<Self> {
        let (command, driver, headers) = bridge_compile_inputs(opt)?;
        let clang = blake3_hex(&fs::read(command).ok()?);
        // Avoid using the shared temporary directory as a default cache.
        let root = std::env::var("LASER_CACHE_DIR")
            .or_else(|_| std::env::var("HOME"))
            .ok()?;
        if root.is_empty() {
            return None;
        }
        let cache = SunfishCache::open_default().ok()?;
        let prefix = format!(
            "bridge-native-v2|{clang}|{}|{opt}|{}|{}|{}|",
            cache.compiler_ver,
            blake3_hex(&driver),
            blake3_hex(&headers),
            blake3_hex(LASER_RT_H.as_bytes()),
        );
        Some(Self { cache, prefix })
    }

    fn key(&self, body: &str) -> String {
        blake3_hex(format!("{}{body}", self.prefix).as_bytes())
    }

    fn trace(key: &str, hash: &str) -> String {
        let check = blake3_hex(format!("bridge1:{key}:{hash}").as_bytes());
        format!("{hash}:{check}\n")
    }

    fn read(&self, key: &str) -> Option<Vec<u8>> {
        let trace = fs::read_to_string(self.cache.trace_path(key)).ok()?;
        let (hash, _) = trace.split_once(':')?;
        if hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            || trace != Self::trace(key, hash)
        {
            return None;
        }
        let bytes = fs::read(self.cache.blob_path(Core, hash)).ok()?;
        (!bytes.is_empty() && blake3_hex(&bytes) == hash).then_some(bytes)
    }

    fn store(&self, key: &str, output: &Path) {
        if let Ok(bytes) = fs::read(output)
            && !bytes.is_empty()
            && let Ok((hash, _)) = self.cache.store_blob(Core, &bytes, true)
        {
            let _ = self
                .cache
                .publish_trace(&self.cache.trace_path(key), &Self::trace(key, &hash));
        }
    }
}

#[derive(Default)]
pub struct Counts {
    pub total: usize,
    pub reused: usize,
}

pub fn compile(units: Vec<Unit>, opt: &str, cache_mixed: bool) -> Result<Counts, String> {
    let reuse = if cache_mixed && units.iter().any(Unit::eligible) {
        Reuse::open(opt)
    } else {
        None
    };
    let results = program::run_jobs(units, program::parallelism(), |unit| {
        unit.build(opt, reuse.as_ref())
    });
    if let Some(reuse) = reuse {
        let _ = reuse.cache.enforce_lru_budget(Core);
    }
    let hits = results?;
    Ok(Counts {
        total: hits.len(),
        reused: hits.into_iter().filter(|hit| *hit).count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_self_contained_emitted_bodies_share_header_identity() {
        let eligible = |s: &str| Unit::new(PathBuf::new(), format!("{LASER_RT_H}{s}")).eligible();
        assert!(eligible("int f(void) { return 0; }"));
        assert!(!Unit::new(PathBuf::new(), "int x;".to_string()).eligible());
        for body in [
            "#include <stddef.h>",
            "%:include <stddef.h>",
            "??=include <stddef.h>",
            "__FILE__",
            "__TIME__",
            "__TIMESTAMP__",
            "__BASE_FILE__",
            "__DATE__",
            "__has_include(<test.h>)",
            "__FI\\\nLE__",
            "_Pragma(\"once\")",
        ] {
            assert!(!eligible(body), "{body}");
        }
    }

    #[test]
    fn corrupt_or_misplaced_entries_are_rebuilt_without_shared_output_links() {
        let root = std::env::temp_dir().join(format!(
            "mixed-{}-{}",
            std::process::id(),
            crate::now_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let output = root.join("out.o");
        let reuse = Reuse {
            cache: SunfishCache::open_at(root.clone(), 1 << 20).unwrap(),
            prefix: "test".to_owned(),
        };
        let body = "int f(void) { return 7; }\n";
        let key = reuse.key(body);
        let build = || {
            Unit::new(output.clone(), format!("{LASER_RT_H}{body}"))
                .build("-O0", Some(&reuse))
                .unwrap()
        };
        assert!(!build());
        let original = fs::read(&output).unwrap();
        assert!(build());
        fs::write(&output, b"changed").unwrap();
        assert_eq!(reuse.read(&key).unwrap(), original);

        let trace = reuse.cache.trace_path(&key);
        let other = reuse.key("int g(void) { return 7; }\n");
        fs::copy(&trace, reuse.cache.trace_path(&other)).unwrap();
        assert!(reuse.read(&other).is_none());
        fs::write(&trace, b"invalid").unwrap();
        assert!(!build());
        let blob = reuse.cache.blob_path(Core, &blake3_hex(&original));
        fs::remove_file(&blob).unwrap();
        fs::write(&blob, b"bad").unwrap();
        assert!(!build());
        assert!(build());
        assert_eq!(fs::read(&output).unwrap(), original);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn ordered_errors_survive_parallel_compilation() {
        let root = std::env::temp_dir().join(format!(
            "mixed-errors-{}-{}",
            std::process::id(),
            crate::now_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let units = vec![
            Unit::new(root.join("a.o"), format!("{LASER_RT_H}#error FIRST\n")),
            Unit::new(root.join("b.o"), "#error SECOND\n".into()),
        ];
        let err = compile(units, "-O0", false).err().unwrap();
        assert!(err.contains("FIRST") && !err.contains("SECOND"), "{err}");
        fs::remove_dir_all(&root).unwrap();
    }
}
