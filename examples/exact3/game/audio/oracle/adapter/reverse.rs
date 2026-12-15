use crate::k::*;
#[derive(Clone, Debug)]
pub struct PcmReverseRing {
    meta: [u64; 3],
    pcm: Vec<f32>,
}
impl PcmReverseRing {
    pub fn new(capacity_frames: usize) -> Self {
        let mut meta = [0; 3];
        let size = ga_ring_request(capacity_frames as u64).unwrap();
        if size == u64::MAX {
            panic!("attempt to multiply with overflow");
        }
        if size == 0 {
            panic!("capacity overflow");
        }
        let pcm = vec![0.; size as usize];
        assert!(ga_ring_bind(&mut meta, pcm.len() as u64, capacity_frames as u64).unwrap());
        Self { meta, pcm }
    }
    pub fn capacity_frames(&self) -> usize {
        ga_ring_capacity(&self.meta).unwrap() as usize
    }
    pub fn len_frames(&self) -> usize {
        ga_ring_len(&self.meta).unwrap() as usize
    }
    pub fn clear(&mut self) {
        ga_ring_clear(&mut self.meta).unwrap();
    }
    pub fn push_interleaved(&mut self, mut samples: &[f32]) {
        let mut span = [0; 2];
        loop {
            let n = ga_ring_loan(&self.meta, true, 0, samples.len() as _, &mut span).unwrap();
            if n == 0 {
                break;
            }
            let (part, rest) = samples.split_at(n as usize);
            let loan = &mut self.pcm[span[0] as usize..span[1] as usize];
            assert_eq!(ga_ring_push(&mut self.meta, loan, part).unwrap(), 0);
            samples = rest;
        }
    }
    pub fn read_reversed(&self, back: usize, count: usize) -> Vec<f32> {
        let mut request = [0; 2];
        let size = ga_ring_output(&self.meta, back as _, count as _, &mut request).unwrap();
        let mut dst = vec![0.; size as usize];
        let mut remaining = &mut dst[..];
        let mut span = [0; 2];
        while !remaining.is_empty() {
            let n = ga_ring_loan(
                &self.meta,
                false,
                request[0],
                remaining.len() as _,
                &mut span,
            )
            .unwrap();
            assert!(n > 0);
            let (part, rest) = remaining.split_at_mut(n as usize);
            let loan = &self.pcm[span[0] as usize..span[1] as usize];
            let frames =
                ga_ring_read(&self.meta, loan, request[0], u64::from(n / 2), part).unwrap();
            assert_eq!(frames, n / 2);
            request[0] += u64::from(frames);
            remaining = rest;
        }
        dst
    }
}
