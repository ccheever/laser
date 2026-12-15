use crate::{
    data::{Data, DecodeError, Writer},
    gc, Sim,
};
use exact_game_durable::{Refusal, Store as DurableStore};
use exact_game_store::Revision;
use std::fmt;
#[cfg(test)]
mod assemble;
mod capture;
#[cfg(test)]
mod format;
mod reader;
pub use capture::AutosaveDelta;
pub use reader::assemble_autosave;
use reader::{name, Root};
pub struct AutosaveTracker {
    prefix: String,
    state: gc::GcAutosaveTracker,
    roots: [Option<Root>; 2],
}
impl AutosaveTracker {
    pub fn new(prefix: impl Into<String>) -> Result<Self, AutosaveError> {
        let prefix = prefix.into();
        if gc::gc_archives_prefix(prefix.as_bytes()).unwrap() != 0 {
            return Err(AutosaveError::InvalidPrefix);
        }
        Ok(Self {
            prefix,
            state: gc::gc_autosave_tracker_new().unwrap(),
            roots: [None, None],
        })
    }
    pub fn open<S: DurableStore>(
        prefix: impl Into<String>,
        store: &S,
    ) -> Result<Self, AutosaveError> {
        let mut t = Self::new(prefix)?;
        t.recover(store)?;
        Ok(t)
    }
    fn current(&self) -> Option<&Root> {
        self.roots[self.state.active as usize].as_ref()
    }
    fn recover<S: DurableStore>(&mut self, store: &S) -> Result<(), AutosaveError> {
        let mut t = self.state;
        for key in store.names()? {
            let value = gc::gc_archives_attempt(self.prefix.as_bytes(), key.as_bytes()).unwrap();
            if value.found != 0 {
                t = gc::gc_archives_observe(&t, value.value).unwrap();
            }
        }
        let (request, slots) = reader::load(store, &self.prefix)?;
        t = gc::gc_archives_observe(&t, request.seen).unwrap();
        let slot = request.slot;
        let (b, p) = slots
            .get(slot as usize)
            .and_then(Option::as_ref)
            .map_or((&[][..], 0), |(r, _)| (&r.b[..], r.index[0]));
        self.state = gc::gc_autosave_tracker_open(&t, slot, b, p).unwrap();
        self.roots = slots.map(|s| s.map(|(r, _)| r));
        Ok(())
    }
    pub fn invalidate_history(&mut self) {
        self.state = gc::gc_autosave_tracker_invalidate_history(&self.state).unwrap()
    }
    pub fn is_uncertain(&self) -> bool {
        gc::gc_autosave_tracker_is_uncertain(&self.state).unwrap()
    }
    pub fn reclaim_owed(&self) -> bool {
        gc::gc_autosave_tracker_reclaim_owed(&self.state).unwrap()
    }

    fn stage(&self, d: &AutosaveDelta, s: &gc::GcAutosaveStats) -> (Root, Vec<u8>) {
        let prior = self.current().filter(|_| d.desc.full == 0);
        let (b, index) = prior.map_or((&[][..], &[][..]), |r| (&r.b[..], &r.index[..]));
        let mut size = d.data.len() + b.len() + 256;
        loop {
            let mut dst = vec![0; size];
            let mut delta = vec![0; size];
            let r = gc::gc_archives_write(
                &d.desc,
                s,
                &d.meta,
                &d.entries,
                &d.pages,
                &d.data,
                b,
                index,
                &mut vec![0; size],
                &mut dst,
                &mut delta,
            )
            .unwrap();
            if r.root != u32::MAX {
                dst.truncate(r.root as usize);
                delta.truncate(r.blob as usize);
                capture::record(|w| {
                    w.push(1);
                    w.extend(d.desc.page_rows.to_le_bytes());
                    w.extend(s.generation.to_le_bytes());
                    w.extend(s.attempt.to_le_bytes());
                    capture::words64(w, &d.meta);
                    capture::words64(w, &d.entries);
                    capture::words32(w, &d.pages);
                    capture::bytes(w, &d.data);
                    capture::bytes(w, b);
                    capture::words32(w, index);
                    capture::bytes(w, &dst);
                    capture::bytes(w, &delta);
                });
                return (
                    Root::parse(dst).expect("K root failed self-validation"),
                    delta,
                );
            }
            size *= 2;
        }
    }

    fn compact<S: DurableStore>(
        &self,
        store: &S,
        r: &mut Root,
        delta: &mut Vec<u8>,
        attempt: u64,
    ) -> Result<u64, AutosaveError> {
        let mut chosen = vec![0; r.live.len() / 2];
        let mut ends = vec![0; chosen.len()];
        let mut blobs = Vec::new();
        let fetch = |key| {
            store
                .get(&name(&self.prefix, 2, key))?
                .ok_or(AutosaveError::Corrupt(
                    "referenced delta blob missing during compaction",
                ))
        };
        let mut pin = |chosen: &mut [u32], i: usize, b: Vec<u8>| {
            chosen[i] = u32::try_from(blobs.len() + 1).unwrap();
            blobs.extend(b);
            ends[i] = blobs.len().try_into().unwrap();
        };
        let mut i = gc::gc_archives_scan(&r.live, attempt, 0).unwrap();
        while i != u32::MAX {
            let at = i as usize * 2;
            let b = fetch(r.live[at])?;
            if gc::gc_archives_sparse(r.live[at + 1], b.len() as u64).unwrap() {
                pin(&mut chosen, i as usize, b);
            }
            i = gc::gc_archives_scan(&r.live, attempt, i + 1).unwrap();
        }
        loop {
            let i = gc::gc_archives_extra(&r.live, &chosen, attempt).unwrap();
            if i == u32::MAX {
                break;
            }
            pin(&mut chosen, i as usize, fetch(r.live[i as usize * 2])?);
        }
        if blobs.is_empty() && chosen.iter().all(|i| *i == 0) {
            return Ok(0);
        }
        let pos = delta.len();
        let mut loan = blobs.len() + 256;
        loop {
            let mut candidate = r.b.clone();
            delta.resize(pos + loan, 0);
            let result = gc::gc_archives_compact(
                &mut candidate,
                &r.refs,
                &r.live,
                &chosen,
                &ends,
                &blobs,
                &mut vec![0; loan],
                delta,
                u32::try_from(pos).unwrap(),
                attempt,
            )
            .unwrap();
            match result.status {
                0 => {
                    delta.truncate(result.end as usize);
                    *r = Root::parse(candidate).unwrap();
                    return Ok(result.count);
                }
                3 => loan *= 2,
                4 => {
                    return Err(DecodeError::Invalid {
                        at: result.offset as usize,
                        what: "valid compact save section",
                    }
                    .into())
                }
                _ => {
                    return Err(AutosaveError::Corrupt(match result.offset {
                        1 => "span slice out of bounds",
                        2 => "span record truncated",
                        3 => "span payload length mismatch",
                        4 => "unknown span compression flag",
                        5 => "span digest mismatch",
                        _ => unreachable!(),
                    }))
                }
            }
        }
    }

    pub fn commit<S: DurableStore>(
        &mut self,
        store: &mut S,
        d: AutosaveDelta,
    ) -> Result<AutosaveStats, AutosaveError> {
        if gc::gc_autosave_tracker_commit(&self.state, &d.desc).unwrap() == 1 {
            self.recover(store)?;
            self.state = gc::gc_archives_recovered(&self.state, &d.desc).unwrap();
        }
        if gc::gc_autosave_tracker_commit(&self.state, &d.desc).unwrap() != 0 {
            return Err(AutosaveError::StaleHistory);
        }
        let s = gc::gc_archives_begin(&self.state, &d.desc).unwrap();
        self.state = gc::gc_archives_observe(&self.state, s.attempt).unwrap();
        let (mut root, mut delta) = self.stage(&d, &s);
        let compacted = self.compact(store, &mut root, &mut delta, s.attempt)?;
        let s = gc::gc_archives_plan(
            &s,
            &root.live,
            root.b.len() as u64,
            delta.len() as u64,
            compacted,
        )
        .unwrap();
        let target = gc::gc_archives_target(&self.state).unwrap();
        let mut request = gc::gc_archives_publish(s.puts, target, 5, true).unwrap();
        let mut result = Ok(());
        while request < 3 {
            let payload = match request {
                2 => &delta,
                _ => &root.b,
            };
            result = store.put(&name(&self.prefix, request, s.attempt), payload);
            request = gc::gc_archives_publish(s.puts, target, request, result.is_ok()).unwrap();
        }
        self.state = gc::gc_archives_ack(&self.state, &d.desc, &s, request == 3).unwrap();
        result?;
        self.roots[target as usize] = Some(root);
        let [a, b] = self
            .roots
            .each_ref()
            .map(|r| r.as_ref().map_or(&[][..], |r| r.live.as_slice()));
        let mut s = s;
        match store.names() {
            Ok(names) => {
                for key in names {
                    if gc::gc_archives_reclaim(self.prefix.as_bytes(), key.as_bytes(), a, b)
                        .unwrap()
                    {
                        match store.drop(&key) {
                            Ok(()) => s = gc::gc_archives_reclaimed(&s).unwrap(),
                            Err(_) => self.state = gc::gc_archives_debt(&self.state).unwrap(),
                        }
                    }
                }
            }
            Err(_) => self.state = gc::gc_archives_debt(&self.state).unwrap(),
        }
        Ok(AutosaveStats {
            generation: s.generation,
            attempt: s.attempt,
            spans_encoded: s.spans_encoded,
            rows_encoded: s.rows_encoded,
            compacted_spans: s.compacted_spans,
            delta_bytes: usize::try_from(s.delta_bytes).unwrap(),
            root_bytes: usize::try_from(s.root_bytes).unwrap(),
            puts: s.puts,
            reclaimed_blobs: usize::try_from(s.reclaimed_blobs).unwrap(),
        })
    }
}

impl fmt::Display for AutosaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (status, detail) = match self {
            Self::Store(e) => (1, e.to_string()),
            Self::Decode(e) => (2, e.to_string()),
            Self::Corrupt(m) => (3, m.to_string()),
            Self::NoCommittedRoot => (4, String::new()),
            Self::InvalidPrefix => (5, String::new()),
            Self::StaleHistory => (6, String::new()),
        };
        let mut dst = vec![0; detail.len() + 64];
        let err = gc::GcAutosaveError { status, detail: 0 };
        let n = gc::gc_autosave_error_message(err, detail.as_bytes(), &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
