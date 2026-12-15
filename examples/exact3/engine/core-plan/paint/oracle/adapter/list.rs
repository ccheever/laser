impl AnimList {
    pub fn new(entries: Box<[AnimEntry]>, exit: bool) -> Self {
        let data = pack_anims(exit, &entries);
        let mut bytes = vec![0; data.len()].into_boxed_slice();
        assert_eq!(
            crate::paint_ffi::cp_anim_list_new(&data, &mut bytes, 0).unwrap(),
            0
        );
        Self {
            bytes,
            entries,
            read: read_animation,
        }
    }
    pub fn entries(&self) -> &[AnimEntry] {
        let count = crate::paint_ffi::cp_anim_list_entries(&self.bytes).unwrap();
        &self.entries[..count as usize]
    }
    pub fn is_exit(&self) -> bool {
        crate::paint_ffi::cp_anim_list_is_exit(&self.bytes).unwrap()
    }
}
impl PartialEq for AnimList {
    fn eq(&self, other: &Self) -> bool {
        crate::paint_ffi::cp_anim_list_equal(&self.bytes, &other.bytes).unwrap()
    }
}
impl Eq for AnimList {}
fn read_animation<'a>(list: &'a AnimList, p: &mut PaintInputs<'a>) {
    let mut ids = [u32::MAX; 6];
    assert!(crate::paint_ffi::cp_paint_read_anim(&mut ids, 0, list.is_exit(), false).unwrap());
    if ids[2] == 0 {
        p.enter_anims = list.entries();
        p.owned_enter_anims = None;
    }
    if ids[4] == 0 {
        p.exit_anims = list.entries();
        p.owned_exit_anims = None;
    }
}
impl AnimList {
    pub(super) fn wire(&self) -> &[u8] {
        &self.bytes
    }
}
