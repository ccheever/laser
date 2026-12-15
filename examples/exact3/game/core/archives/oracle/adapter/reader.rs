use super::AutosaveError;
use crate::gc;
use exact_game_durable::Store as DurableStore;

pub(super) fn name(prefix: &str, slot: u32, attempt: u64) -> String {
    let mut dst = [0; 51];
    let n = gc::gc_archives_name(prefix.as_bytes(), slot, attempt, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
pub(super) fn word(b: &[u8], p: usize) -> u64 {
    u64::from_le_bytes(b[p..p + 8].try_into().unwrap())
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
    pub fn generation(&self) -> u64 {
        word(&self.b, 16)
    }
    pub fn attempt(&self) -> u64 {
        word(&self.b, 24)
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
    seen: &mut [u64; 2],
) -> Result<Slots, AutosaveError> {
    let mut slots = [None, None];
    for slot in 0..2 {
        if let Some(b) = store.get(&name(prefix, slot as u32, 0))? {
            if let Some(root) = Root::parse(b) {
                seen[slot] = root.attempt();
                if let Some(tape) = root.load(store, prefix)? {
                    slots[slot] = Some((root, tape));
                }
            }
        }
    }
    Ok(slots)
}
pub(super) fn select(slots: &Slots) -> u32 {
    let valid = u32::from(slots[0].is_some()) + 2 * u32::from(slots[1].is_some());
    let [a, b] = slots
        .each_ref()
        .map(|s| s.as_ref().map_or(0, |(r, _)| r.generation()));
    gc::gc_archives_select(valid, a, b).unwrap()
}
pub fn assemble_autosave<S: DurableStore>(
    store: &S,
    prefix: &str,
) -> Result<Vec<u8>, AutosaveError> {
    if gc::gc_archives_prefix(prefix.as_bytes()).unwrap() != 0 {
        return Err(AutosaveError::InvalidPrefix);
    }
    let mut slots = load(store, prefix, &mut [0; 2])?;
    loop {
        let at = select(&slots) as usize;
        let Some(slot) = slots.get_mut(at) else { break };
        let (root, tape) = slot.take().unwrap();
        if let Some(bytes) = root.assemble(&tape) {
            return Ok(bytes);
        }
    }
    Err(AutosaveError::NoCommittedRoot)
}
