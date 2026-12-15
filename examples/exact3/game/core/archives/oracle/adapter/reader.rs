use super::AutosaveError;
use crate::gc;
use exact_game_durable::Store as DurableStore;

pub(super) fn name(prefix: &str, slot: u32, attempt: u64) -> String {
    let mut dst = [0; 51];
    let n = gc::gc_archives_name(prefix.as_bytes(), slot, attempt, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
pub(super) struct Root {
    pub b: Vec<u8>,
    pub index: Vec<u32>,
    pub refs: Vec<u32>,
    pub live: Vec<u64>,
}
impl Root {
    pub fn parse(b: Vec<u8>) -> Option<Self> {
        let mut size = 256;
        loop {
            let (mut index, mut refs, mut live, mut nodes) =
                (vec![0; size], vec![0; size], vec![0; size], vec![0; size]);
            match gc::gc_archives_decode(&b, &mut index, &mut refs, &mut live, &mut nodes).unwrap()
            {
                0 => {
                    refs.truncate(index[5] as usize);
                    live.truncate(index[6] as usize * 2);
                    return Some(Self {
                        b,
                        index,
                        refs,
                        live,
                    });
                }
                7 => size *= 2,
                _ => return None,
            }
        }
    }
    fn load<S: DurableStore>(
        &self,
        store: &S,
        prefix: &str,
    ) -> Result<Option<Vec<u8>>, AutosaveError> {
        let mut ends = Vec::new();
        let mut blobs = Vec::new();
        for entry in self.live.chunks_exact(2) {
            let Some(blob) = store.get(&name(prefix, 2, entry[0]))? else {
                return Ok(None);
            };
            if !gc::gc_archives_header(&blob, entry[0]).unwrap() {
                return Ok(None);
            }
            blobs.extend(blob);
            ends.push(blobs.len().try_into().unwrap());
        }
        let mut tape = vec![0; blobs.len() + 64];
        loop {
            let r =
                gc::gc_archives_expand(&self.b, &self.refs, &self.live, &ends, &blobs, &mut tape)
                    .unwrap();
            match r.status {
                0 => {
                    tape.truncate(r.length as usize);
                    return Ok(Some(tape));
                }
                3 => tape.resize(tape.len() * 2, 0),
                _ => return Ok(None),
            }
        }
    }
    fn assemble(&self, tape: &[u8]) -> Option<Vec<u8>> {
        let mut n = tape.len() + self.b.len() + 64;
        loop {
            let mut dst = vec![0; n];
            let r = gc::gc_assemble_autosave(
                &self.b,
                &self.index,
                tape,
                &mut vec![0; self.index.len()],
                &mut vec![0; n],
                &mut dst,
            )
            .unwrap();
            match r.status {
                0 => {
                    dst.truncate(r.length as usize);
                    return Some(dst);
                }
                3 => n *= 2,
                _ => return None,
            }
        }
    }
}
pub(super) type Slots = [Option<(Root, Vec<u8>)>; 2];
pub(super) fn load<S: DurableStore>(
    store: &S,
    prefix: &str,
) -> Result<(gc::GcArchivesRead, Slots), AutosaveError> {
    let mut slots = [None, None];
    let mut request = gc::gc_archives_start().unwrap();
    while request.request == 1 {
        let slot = request.slot as usize;
        let root = store
            .get(&name(prefix, request.slot, 0))?
            .and_then(Root::parse);
        if let Some(root) = root {
            let tape = root.load(store, prefix)?;
            request = gc::gc_archives_loaded(&request, &root.b, tape.is_some()).unwrap();
            slots[slot] = tape.map(|b| (root, b));
        } else {
            request = gc::gc_archives_loaded(&request, &[], false).unwrap();
        }
    }
    Ok((request, slots))
}
pub fn assemble_autosave<S: DurableStore>(
    store: &S,
    prefix: &str,
) -> Result<Vec<u8>, AutosaveError> {
    if gc::gc_archives_prefix(prefix.as_bytes()).unwrap() != 0 {
        return Err(AutosaveError::InvalidPrefix);
    }
    let (mut request, mut slots) = load(store, prefix)?;
    while request.request == 2 {
        let (root, tape) = slots[request.slot as usize].take().unwrap();
        if let Some(bytes) = root.assemble(&tape) {
            return Ok(bytes);
        }
        request = gc::gc_archives_fallback(&request).unwrap();
    }
    Err(AutosaveError::NoCommittedRoot)
}
