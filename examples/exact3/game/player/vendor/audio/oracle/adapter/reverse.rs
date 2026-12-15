use crate::k::*;
#[derive(Clone, Debug)]
pub struct PcmReverseRing {
    meta: [u32; 3],
    pcm: Vec<f32>,
}
impl PcmReverseRing {
    pub fn new(capacity_frames: usize) -> Self {
        let mut meta = [0; 3];
        let size = ga_ring_request(capacity_frames as u64).unwrap();
        let pcm = vec![0.; size as usize];
        assert!(ga_ring_bind(&mut meta, &pcm, capacity_frames as u64).unwrap());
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
    pub fn push_interleaved(&mut self, samples: &[f32]) {
        assert_eq!(
            ga_ring_push(&mut self.meta, &mut self.pcm, samples).unwrap(),
            0
        );
    }
    pub fn read_reversed(&self, back: usize, count: usize) -> Vec<f32> {
        let mut request = [0; 2];
        let size = ga_ring_output(&self.meta, back as _, count as _, &mut request).unwrap();
        let mut dst = vec![0.; size as _];
        let frames = ga_ring_read(&self.meta, &self.pcm, request[0], request[1], &mut dst).unwrap();
        assert_ne!(frames, u32::MAX);
        dst
    }
}
