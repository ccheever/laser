
// Metal retains the stage metadata. K owns the length words and decides
// whether this pass must send a fresh sizes buffer to the encoder.
#[derive(Clone, Copy, Default)]
struct Sizes([u64; 32]);

impl Sizes {
    fn pipeline(&mut self) {
        gm_passes::gm_passes_sizes(&mut self.0, 0, 0, 0).unwrap();
    }

    fn bind(&mut self, slot: u8, size: u64) {
        gm_passes::gm_passes_sizes(&mut self.0, 1, slot.into(), size).unwrap();
    }

    fn upload(&mut self) -> bool {
        gm_passes::gm_passes_sizes(&mut self.0, 2, 0, 0).unwrap()
    }

    fn length(&self, slot: u8) -> u64 {
        self.0[slot as usize]
    }
}
