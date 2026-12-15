"""Connect the leaf, job settlement and the two readers to a K session."""
def install(src, save, substitute, adapter):
    # The driver substitutions have run. Work on that same scratch copy.
    def load(name):
        return (src/name).read_text()
    leaf=load("leaf.rs").replace("self.intrinsic.get(&id).copied()", "self.intrinsic.get(id)")
    leaf=substitute(leaf,"    pub(crate) fn clear_intrinsic", "\n}\n\npub(crate) type Typography","")
    save("leaf.rs",leaf+(adapter/"sizes.rs").read_text())
    text=substitute(load("lib.rs"),"    intrinsic: BTreeMap", "    /// Measurement candidates",
                    "    intrinsic: leaf::NaturalSizes,")
    text=text.replace("intrinsic: BTreeMap::new(),\n            intrinsic_before: None,", "intrinsic: leaf::NaturalSizes::new(),")
    text=text.replace("self.intrinsic_before = None;", "assert_eq!(self.intrinsic.control(3,0),0);")
    text=substitute(text,"        if let Some(intrinsic) = self.intrinsic_before.take()", "        if let Some(reservations)",
                    "        assert_eq!(self.intrinsic.control(4,0),0);")
    assert "intrinsic_before" not in text
    save("lib.rs",text)
    save("flush.rs",load("flush.rs").replace("self.intrinsic.get(&child).copied()", "self.intrinsic.get(child)"))
    state=load("state.rs").replace("            intrinsic_before,\n","")
    state=state.replace("intrinsic_before.is_some()", "intrinsic.control(5,0)>>32!=0")
    # The diagnostic remains Rust-owned and uses K's order directly.
    save("state.rs",state+"""
impl core::fmt::Debug for super::leaf::NaturalSizes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut map=f.debug_map();
        for index in 0..self.control(5,0) as u32 {
            let key=self.control(6,index);
            let id=exact_core::SlotId{slot:(key>>32) as u32,generation:key as u32};
            map.entry(&id,&self.get(id).unwrap());
        }
        map.finish()
    }
}
""")
