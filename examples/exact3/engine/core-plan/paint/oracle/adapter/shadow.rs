impl PartialEq for ShadowList {
    fn eq(&self, other: &Self) -> bool {
        crate::paint_ffi::cp_shadow_list_equal(&self.bytes, &other.bytes).unwrap()
    }
}
impl Eq for ShadowList {}
impl ShadowList {
    pub fn new(layers: Box<[ShadowLayer]>) -> Self {
        let data = pack_shadows(&layers);
        let mut bytes = vec![0; data.len()].into_boxed_slice();
        assert_eq!(
            crate::paint_ffi::cp_shadow_list_new(&data, &mut bytes, 0).unwrap(),
            0
        );
        Self {
            layers,
            bytes,
            read: read_layers,
        }
    }
    pub fn layers(&self) -> &[ShadowLayer] {
        let count = crate::paint_ffi::cp_shadow_list_layers(&self.bytes).unwrap();
        &self.layers[..count as usize]
    }
}
fn read_layers<'a>(list: &'a ShadowList, p: &mut PaintInputs<'a>) {
    let mut ids = [u32::MAX; 6];
    assert!(crate::paint_ffi::cp_paint_read_shadow(&mut ids, 0, false).unwrap());
    if ids[0] == 0 {
        p.shadows = list.layers();
    }
}
impl ShadowList {
    pub(super) fn wire(&self) -> &[u8] {
        &self.bytes
    }
}
