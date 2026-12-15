use contract_syntax::{scope::FileRefSummary, File};
use exact_forma as forma;
use session_bindings::ffi as k;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct CachedFileUnit {
    pub(crate) file: Arc<File>,
    pub(crate) summary: Arc<FileRefSummary>,
}

// Foreign payloads stay opaque. K owns numeric paths and their bytes.
type Slots<V> = Vec<Option<V>>;
#[derive(Default)]
pub(crate) struct FileLoad {
    before: u64,
    spill: Slots<CachedFileUnit>,
    begun: bool,
}

struct Loan<V> {
    words: Vec<u64>,
    values: Slots<V>,
    ends: Vec<u32>,
    names: Vec<u8>,
}

impl<V> Default for Loan<V> {
    fn default() -> Self {
        Self {
            words: Vec::new(),
            values: Vec::new(),
            ends: Vec::new(),
            names: Vec::new(),
        }
    }
}

const CAP: usize = 1024;
const MISS: u32 = u32::MAX;

impl<V> Loan<V> {
    fn reserve(&mut self, files: bool) {
        if self.words.is_empty() {
            self.words
                .resize(9 + 6 * CAP * if files { 2 } else { 1 }, 0);
        }
    }
    fn path_id(&mut self, path: &Path, files: bool) -> u32 {
        let raw = path.as_os_str().as_encoded_bytes();
        if self.ends.is_empty() {
            self.ends.resize(2 + CAP * if files { 2 } else { 1 }, 0);
        }
        loop {
            let id = k::cli_cache_path(
                &self.words,
                CAP as u32,
                files,
                raw,
                &mut self.names,
                &mut self.ends,
            )
            .unwrap();
            if id != u32::MAX - 4 {
                assert!((id as usize) < self.ends.len() - 1);
                return id;
            }
            let len = self
                .names
                .len()
                .checked_add(raw.len())
                .unwrap()
                .max(512)
                .max(self.names.len().saturating_mul(2));
            self.names.resize(u32::try_from(len).unwrap() as usize, 0);
        }
    }

    fn clear(&mut self) {
        if !self.words.is_empty() {
            assert!(k::cli_session_cache_clear(&mut self.words).unwrap());
        }
        self.values.clear();
        self.ends.clear();
        self.names.clear();
    }
    fn apply(&mut self, action: u32, spill: &mut Slots<V>, fresh: Option<V>) -> &V {
        let slot = (action & 4095) as usize;
        let other = ((action >> 12) & 4095) as usize;
        assert!(slot < CAP);
        if slot == self.values.len() {
            self.values.push(None)
        }
        if other != 0 {
            let index = other - 1 - CAP;
            if index == spill.len() {
                spill.push(None)
            }
            std::mem::swap(&mut self.values[slot], &mut spill[index]);
            if action & (1 << 24) != 0 {
                spill[index] = None
            }
        }
        if fresh.is_some() {
            self.values[slot] = fresh
        }
        self.values[slot].as_ref().unwrap()
    }
}

/// Session tables with Rust artifact leases.
#[derive(Default)]
pub struct SessionCache {
    stats: [u64; 7],
    files: Loan<CachedFileUnit>,
    designs: Loan<Arc<forma::Design>>,
    data: Loan<Arc<str>>,
}

impl SessionCache {
    /// Read the counters from K.
    pub fn stats(&self) -> CacheStats {
        let a = k::cli_session_cache_stats(&self.stats).unwrap();
        CacheStats {
            file_hits: a.file_hits,
            file_misses: a.file_misses,
            design_hits: a.design_hits,
            design_misses: a.design_misses,
            data_hits: a.data_hits,
            data_misses: a.data_misses,
        }
    }
    /// Reset just the counters.
    pub fn reset_stats(&mut self) {
        assert!(k::cli_session_cache_reset_stats(&mut self.stats).unwrap())
    }
    /// Drop all three sets of leases.
    pub fn clear(&mut self) {
        self.files.clear();
        self.designs.clear();
        self.data.clear()
    }
    pub(crate) fn file_load(&self) -> FileLoad {
        FileLoad {
            before: self.stats[6],
            ..Default::default()
        }
    }
    pub(crate) fn parse_unit(
        &mut self,
        load: &mut FileLoad,
        path: &Path,
        src: &str,
        source_id: u32,
    ) -> Result<(File, Arc<FileRefSummary>), contract_syntax::Partial> {
        self.files.reserve(true);
        if !load.begun {
            let mut start = self.stats;
            start[6] = load.before;
            assert!(k::cli_file_load(&mut self.files.words, &start).unwrap());
            load.begun = true;
        }
        let id = self.files.path_id(path, true);
        let mut action =
            k::cli_parse_unit(&mut self.stats, &mut self.files.words, id, src.as_bytes()).unwrap();
        let mut fresh = None;
        if action == MISS {
            let result = contract_syntax::parse_source_partial_raw(src, 0);
            action = k::cli_session_cache_complete(
                &mut self.stats,
                &mut self.files.words,
                result.is_ok(),
            )
            .unwrap();
            let parsed = result.map_err(|mut partial| {
                if source_id != 0 {
                    for err in &mut partial.errors {
                        err.span.source_id = source_id
                    }
                    if let Some(file) = &mut partial.file {
                        file.remap_source_id(source_id)
                    }
                }
                partial
            })?;
            let summary = Arc::new(contract_syntax::scope::summary(&parsed));
            fresh = Some(CachedFileUnit {
                file: Arc::new(parsed),
                summary,
            });
        }
        let value = self.files.apply(action, &mut load.spill, fresh);
        let mut file = (*value.file).clone();
        if source_id != 0 {
            file.remap_source_id(source_id)
        }
        Ok((file, value.summary.clone()))
    }
    /// Supply an uncached Forma result only when requested.
    pub fn parse_design(
        &mut self,
        text: &str,
    ) -> Result<Arc<forma::Design>, Vec<forma::Diagnostic>> {
        self.designs.reserve(false);
        let mut action = k::cli_session_cache_parse_design(
            &mut self.stats,
            &mut self.designs.words,
            text.as_bytes(),
        )
        .unwrap();
        let mut fresh = None;
        if action == MISS {
            let result = forma::parse(text);
            action = k::cli_session_cache_complete(
                &mut self.stats,
                &mut self.designs.words,
                result.is_ok(),
            )
            .unwrap();
            fresh = Some(Arc::new(result?));
        }
        Ok(self.designs.apply(action, &mut Vec::new(), fresh).clone())
    }
    pub(crate) fn intern_data_bytes(
        &mut self,
        path: &Path,
        bytes: Vec<u8>,
    ) -> Result<Arc<str>, std::string::FromUtf8Error> {
        self.data.reserve(false);
        let id = self.data.path_id(path, false);
        let mut action =
            k::cli_intern_data_bytes(&mut self.stats, &mut self.data.words, id, &bytes).unwrap();
        let mut fresh = None;
        if action == MISS - 1 {
            return Err(String::from_utf8(bytes).unwrap_err());
        }
        if action == MISS {
            action =
                k::cli_session_cache_complete(&mut self.stats, &mut self.data.words, true).unwrap();
            fresh = Some(String::from_utf8(bytes)?.into());
        }
        Ok(self.data.apply(action, &mut Vec::new(), fresh).clone())
    }
}
