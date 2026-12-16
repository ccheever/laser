use super::Gen;
use crate::dt_ffi as k;

// Only K interprets these loans. A failed append leaves the published
// prefix intact. Retry the same operation with more writable backing.
fn lend(bytes: &mut Vec<u8>, mut op: impl FnMut(&mut [u8], u32) -> u32) {
    let used = u32::try_from(bytes.len()).unwrap();
    loop {
        bytes.resize(bytes.capacity().clamp(16, u32::MAX as usize), 0);
        match op(bytes, used) {
            u32::MAX => {
                assert!(bytes.len() < u32::MAX as usize);
                let next=bytes.len().saturating_mul(2).min(u32::MAX as usize);
                bytes.reserve_exact(next-bytes.len());
            },
            n => {
                assert!(n as usize <= bytes.len());
                bytes.truncate(n as usize);
                break;
            }
        }
    }
}

impl Gen<'_> {
    pub(crate) fn wrote(&mut self, slot: &str) {
        lend(&mut self.written, |dst,n| k::dt_gen_wrote(dst,n,slot.as_bytes()).unwrap());
    }

    pub(crate) fn join_written(&mut self, arm: Vec<u8>) {
        lend(&mut self.written, |dst,n| k::dt_gen_join(dst,n,&arm).unwrap());
    }

    pub(crate) fn stale(&self, name: &str) -> bool {
        k::dt_gen_stale(&self.reads, &self.written, name.as_bytes()).unwrap()
    }

    pub(crate) fn note_reads(&mut self, name: &str, text: &str) {
        let mut spans = vec![0; text.len()];
        let n = k::dt_gen_names(text.as_bytes(), &mut spans).unwrap();
        let mut next = Vec::with_capacity(self.reads.len());
        lend(&mut next, |dst,_| k::dt_gen_note(&self.reads, name.as_bytes(),
            text.as_bytes(), &spans[..n as usize], dst).unwrap());
        self.reads = next;
    }

    pub(crate) fn readable(&mut self, path: &str) -> String {
        #[cfg(test)]
        let bypass = self.size.stale_reads;
        #[cfg(not(test))]
        let bypass = false;
        let mut used = u32::try_from(self.snapshots.len()).unwrap();
        let mut result = Vec::new();
        lend(&mut result, |dst,_| {
            self.snapshots.resize((used as usize).saturating_add(dst.len()).min(u32::MAX as usize), 0);
            let n = k::dt_gen_readable(&self.reads, &self.written, path.as_bytes(),
                bypass, &mut self.snapshots, &mut used, dst).unwrap();
            n
        });
        self.snapshots.truncate(used as usize);
        String::from_utf8(result).unwrap()
    }

    pub(crate) fn snapshot_lets(&mut self, pad: &str) -> String {
        let mut used = u32::try_from(self.snapshots.len()).unwrap();
        let mut result = Vec::new();
        lend(&mut result, |dst,_| k::dt_gen_lets(&self.snapshots, &mut used, pad.as_bytes(), dst).unwrap());
        self.snapshots.truncate(used as usize);
        String::from_utf8(result).unwrap()
    }
}
