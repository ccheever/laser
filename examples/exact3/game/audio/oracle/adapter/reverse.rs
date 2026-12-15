use crate::k::*;
#[derive(Clone, Debug)]
pub struct PcmReverseRing {
    meta: [u32; 3],
    pcm: Vec<f32>,
}
impl PcmReverseRing {
    pub fn new(capacity_frames: usize) -> Self {
        let mut meta = [0; 3];
        let bytes = ga_ring_new(&mut meta, capacity_frames.try_into().unwrap()).unwrap();
        assert_ne!(bytes, 0);
        Self {
            meta,
            pcm: vec![0.; bytes as usize / 4],
        }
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
        let back = back.try_into().unwrap_or(u32::MAX);
        let count = count.try_into().unwrap_or(u32::MAX);
        let n = ga_ring_window(&self.meta, back, count).unwrap();
        let mut dst = vec![0.; n as usize * 2];
        assert_eq!(
            ga_ring_read(&self.meta, &self.pcm, back, count, &mut dst).unwrap(),
            n
        );
        dst
    }
}
