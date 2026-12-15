// Keep the original field metadata for schema inspection. The concrete row
// owns no heap. Row 18 reads and writes all six words in canonical order.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ManifoldKey {
    pub low: EntityKey,
    pub high: EntityKey,
    pub low_subshape: u32,
    pub high_subshape: u32,
}
impl SavedField for ManifoldKey { const INLINE: bool = true; }
impl Named for ManifoldKey { const NAME: &'static str = PcManifoldMetadata::NAME; }
impl Data for ManifoldKey {
    fn shape() -> Shape { PcManifoldMetadata::shape() }
    fn about() -> About { PcManifoldMetadata::about() }
    fn encode(&self, w: &mut Writer) {
        let fields = [
            self.low.index, self.low.generation, self.high.index, self.high.generation,
            self.low_subshape, self.high_subshape,
        ].map(u64::from);
        let mut bytes = [0; 24];
        let n = crate::ffi::pc_row_encode(18, &fields, &mut bytes).unwrap();
        assert_eq!(n, 24);
        w.raw(&bytes);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut fields = [0; 6];
        let base = r.position();
        let read = crate::ffi::pc_row_decode(18, r.rest(), &mut fields).unwrap();
        r.take(read.pos as usize)?;
        if read.code == 1 { return Err(DecodeError::End { at: base + read.at as usize }); }
        assert_eq!(read.code, 0);
        let [a, b, c, d, low_subshape, high_subshape] = fields.map(|word| word as u32);
        Ok(Self {
            low: EntityKey { index: a, generation: b },
            high: EntityKey { index: c, generation: d },
            low_subshape, high_subshape,
        })
    }
}
