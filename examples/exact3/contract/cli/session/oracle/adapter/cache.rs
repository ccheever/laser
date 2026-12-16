use contract_syntax::{File, scope::FileRefSummary};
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
pub(crate) struct FileLoad {
    state: k::CliFileLoad,
    spill: Slots<CachedFileUnit>,
    saved: Vec<u64>,
    names: Vec<u8>,
}

impl Default for FileLoad {
    fn default() -> Self {
        Self {
            state: k::cli_cache_start(&[0; 7]).unwrap(),
            spill: Vec::new(),
            saved: Vec::new(),
            names: Vec::new(),
        }
    }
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
            let capacity = k::cli_lease_reserve(files).unwrap() as usize;
            assert!(capacity >= CAP);
            self.words.resize(9 + 6 * capacity, 0);
        }
    }
    fn acquire(
        &mut self,
        stats: &mut [u64; 7],
        load: &mut k::CliFileLoad,
        path: &Path,
        src: &[u8],
        files: bool,
    ) -> u32 {
        self.reserve(files);
        let raw = path.as_os_str().as_encoded_bytes();
        if self.ends.is_empty() {
            self.ends.resize(2 + CAP * if files { 2 } else { 1 }, 0);
        }
        loop {
            let action = k::cli_cache_acquire(
                stats,
                &mut self.words,
                load,
                &mut self.names,
                &mut self.ends,
                raw,
                src,
                files,
            )
            .unwrap();
            if action != u32::MAX - 4 {
                return action;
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
            let files = self.words.len() > 9 + 6 * CAP;
            assert_eq!(
                k::cli_lease_clear(files).unwrap() as usize,
                (self.words.len() - 9) / 6
            );
            assert!(k::cli_session_cache_clear(&mut self.words).unwrap());
        }
        self.values.clear();
        self.ends.clear();
        self.names.clear();
    }
    fn apply(
        &mut self,
        owner: &mut k::CliSessionCache,
        tick: u64,
        action: k::CliResult,
        spill: &mut Slots<V>,
        fresh: Option<V>,
    ) -> &V {
        let files = self.words.len() > 9 + 6 * CAP;
        let choice = k::cli_lease_apply(owner, action, files, fresh.is_some(), tick).unwrap();
        assert_eq!(choice.status, action.status);
        let slot = action.value as usize;
        assert!(slot < CAP);
        if slot == self.values.len() {
            self.values.push(None)
        }
        let index = action.remaining as usize;
        let other = if choice.status == 0 {
            None
        } else {
            if index == spill.len() {
                spill.push(None)
            }
            spill[index].take()
        };
        let mut values = [self.values[slot].take(), other, fresh];
        self.values[slot] = values[choice.value as usize].take();
        if choice.status != 0 && choice.remaining != MISS {
            spill[index] = values[choice.remaining as usize].take();
        }
        self.values[slot].as_ref().unwrap()
    }
}

/// Session tables with Rust artifact leases.
pub struct SessionCache {
    pub(crate) owner: k::CliSessionCache,
    stats: [u64; 7],
    files: Loan<CachedFileUnit>,
    designs: Loan<Arc<forma::Design>>,
    data: Loan<Arc<str>>,
}

impl Default for SessionCache {
    fn default() -> Self {
        Self {
            owner: k::cli_owner_new().unwrap(),
            stats: [0; 7],
            files: Default::default(),
            designs: Default::default(),
            data: Default::default(),
        }
    }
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
            state: {
                assert_eq!(self.owner.tick, self.stats[6]);
                assert_ne!(self.owner.stats, 0);
                k::cli_cache_start(&self.stats).unwrap()
            },
            spill: Vec::new(),
            saved: Vec::new(),
            names: Vec::new(),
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
        let raw = path.as_os_str().as_encoded_bytes();
        let files = &mut self.files;
        if files.ends.is_empty() {
            files.ends.resize(2 + 2 * CAP, 0);
        }
        if load.saved.is_empty() {
            load.saved.resize(2 + 6 * CAP, 0);
        }
        let mut action = loop {
            let need = (load.saved[1] as usize)
                .checked_add(files.names.len())
                .unwrap();
            if load.names.len() < need {
                load.names.resize(need, 0);
            }
            let answer = k::cli_file_probe(
                &mut self.stats,
                &mut files.words,
                &mut load.state,
                &mut files.names,
                &mut files.ends,
                &mut load.saved,
                &mut load.names,
                raw,
                src.as_bytes(),
            )
            .unwrap();
            if answer != MISS - 4 {
                break answer;
            }
            let len = files
                .names
                .len()
                .checked_add(raw.len())
                .unwrap()
                .max(512)
                .max(files.names.len().saturating_mul(2));
            files.names.resize(u32::try_from(len).unwrap() as usize, 0);
        };
        let mut fresh = None;
        if action == MISS {
            let result = contract_syntax::parse_source_partial_raw(src, 0);
            action = k::cli_file_complete(
                &mut self.stats,
                &mut files.words,
                &files.names,
                &files.ends,
                &mut load.saved,
                &mut load.names,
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
        let value = self.files.apply(
            &mut self.owner,
            self.stats[6],
            k::cli_cache_transfer(action).unwrap(),
            &mut load.spill,
            fresh,
        );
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
        Ok(self
            .designs
            .apply(
                &mut self.owner,
                self.stats[6],
                k::cli_cache_transfer(action).unwrap(),
                &mut Vec::new(),
                fresh,
            )
            .clone())
    }
    pub(crate) fn intern_data_bytes(
        &mut self,
        path: &Path,
        bytes: Vec<u8>,
    ) -> Result<Arc<str>, std::string::FromUtf8Error> {
        let action = self.data.acquire(
            &mut self.stats,
            &mut Default::default(),
            path,
            &bytes,
            false,
        );
        if action == MISS - 1 {
            return Err(String::from_utf8(bytes).unwrap_err());
        }
        let transfer = k::cli_cache_transfer(action).unwrap();
        let fresh = if transfer.progress != 0 {
            Some(String::from_utf8(bytes)?.into())
        } else {
            None
        };
        Ok(self
            .data
            .apply(
                &mut self.owner,
                self.stats[6],
                transfer,
                &mut Vec::new(),
                fresh,
            )
            .clone())
    }
}
