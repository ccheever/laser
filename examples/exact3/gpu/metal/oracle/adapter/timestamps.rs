use super::*;

#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/sampling.rs"));
}
#[cfg(test)]
#[allow(unsafe_code, unused_imports, dead_code)]
mod ticks {
    include!(concat!(env!("GM_WORK"), "/abi/ticks.rs"));
}

pub(super) struct Submission {
    buffer: Obj<dyn MTLCounterSampleBuffer>,
    pages: Vec<Vec<u32>>,
}

impl Submission {
    pub(super) fn attach_pass(
        &mut self,
        pass: u32,
    ) -> Option<(&ProtocolObject<dyn MTLCounterSampleBuffer>, usize, usize)> {
        loop {
            let first = self.pages.len() == 1;
            let page = self.pages.last_mut().unwrap();
            let result =
                k::gm_timestamp_attach(page, self.buffer.sampleCount() as u64, pass, first)
                    .unwrap();
            match result >> 32 {
                0 if result == u32::MAX as u64 => return None,
                0 => {
                    return Some((
                        &*self.buffer,
                        (result >> 16) as usize,
                        (result & 65535) as usize,
                    ));
                }
                words if result & 1 == 1 => self.pages.push(vec![0; words as usize]),
                words => page.resize(words as usize, 0),
            }
        }
    }
}

pub(super) struct Timestamps {
    set: Obj<dyn MTLCounterSet>,
    base: (u64, u64),
    pool: [u64; 4],
    handles: [Option<Obj<dyn MTLCounterSampleBuffer>>; 3],
}

impl Timestamps {
    pub(super) fn new(raw: &ProtocolObject<dyn MTLDevice>) -> Result<Self, String> {
        let set = ffi::timestamp_counter_set(raw);
        let mut diagnostic = [0u8; 64];
        let n = k::gm_timestamp_open(set.is_some(), &mut diagnostic).unwrap();
        if n != 0 {
            return Err(String::from_utf8(diagnostic[..n as usize].to_vec()).unwrap());
        }
        Ok(Self {
            set: set.unwrap(),
            base: ffi::sample_timestamps(raw),
            pool: [0; 4],
            handles: Default::default(),
        })
    }

    pub(super) fn begin(
        &mut self,
        raw: &ProtocolObject<dyn MTLDevice>,
        expected_passes: usize,
    ) -> Result<Submission, String> {
        let mut plan = [0; 3];
        let choice =
            k::gm_timestamp_begin(&mut self.pool, expected_passes as u64, &mut plan).unwrap();
        let [cap, requested, tail] = plan;
        let buffer = match choice {
            3 => ffi::counter_sample_buffer(raw, &self.set, requested as usize)?,
            slot => {
                self.handles.swap(slot as usize, tail as usize);
                self.handles[tail as usize].take().unwrap()
            }
        };
        Ok(Submission {
            buffer,
            pages: vec![vec![0; cap as usize + 2]],
        })
    }

    pub(super) fn finish(
        &mut self,
        raw: &ProtocolObject<dyn MTLDevice>,
        sub: Submission,
    ) -> Vec<ReplyBody> {
        let (c1, g1) = ffi::sample_timestamps(raw);
        let n = k::gm_timestamp_resolve(&sub.pages[0]).unwrap();
        let samples = ffi::resolve_timestamps(&sub.buffer, n as usize).unwrap_or_default();
        let mut replies = Vec::new();
        let mut reply = [0; 2];
        for page in &sub.pages {
            let count = k::gm_timestamp_count(page).unwrap();
            replies.reserve(count as usize);
            for slot in 0..count {
                assert!(
                    k::gm_timestamp_finish(
                        page,
                        &samples,
                        slot,
                        self.base.0,
                        self.base.1,
                        c1,
                        g1,
                        &mut reply
                    )
                    .unwrap()
                );
                replies.push(ReplyBody::PassTime {
                    pass: reply[0] as u32,
                    nanos: (reply[1] != u64::MAX).then_some(reply[1]),
                });
            }
        }
        let slot =
            k::gm_timestamp_recycle(&mut self.pool, sub.buffer.sampleCount() as u64).unwrap();
        if slot != 3 {
            self.handles[slot as usize] = Some(sub.buffer);
        }
        replies
    }

    pub(super) fn clear(&mut self) {
        loop {
            let slot = k::gm_timestamp_clear(&mut self.pool).unwrap();
            if slot == 3 {
                break;
            }
            self.handles[slot as usize] = None;
        }
    }
}

#[cfg(test)]
pub(super) fn convert_ticks(
    start: u64,
    end: u64,
    (c0, g0): (u64, u64),
    (c1, g1): (u64, u64),
) -> Option<u64> {
    let ns = ticks::gm_convert_ticks(start, end, c0, g0, c1, g1).unwrap();
    (ns != u64::MAX).then_some(ns)
}
