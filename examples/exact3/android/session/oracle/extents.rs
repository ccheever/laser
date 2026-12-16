#[path="../src/ranges.rs"]
mod ranges;
fn extents(minimum:usize)->usize {
    use exact_scene::{Array,Revision,Side,Visit,each_side};
    struct Resize<'a>(&'a mut Revision,usize);
    impl Visit for Resize<'_>{
        fn side<R:Side>(&mut self){R::rows_mut(self.0).resize(self.1,R::default());}
    }
    let mut r=Revision::default();
    let arrays:Vec<_>=Array::SPELLINGS.split(' ').filter_map(Array::named).collect();
    assert!(!arrays.is_empty());
    let mut seen=0usize;
    let mut seed=0x124deafbu32;
    while seen<minimum{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=(seed>>25) as usize;
        r.nodes.resize(n,Default::default());
        r.children.resize(n/2,0);
        r.removals.resize(n%19,Default::default());
        r.replaces.resize(n%7,Default::default());
        r.utf8.resize(n*2,0);
        each_side(&mut Resize(&mut r,n));
        let view=ranges::RevisionView(&r);
        for &a in &arrays {
            let (ptr,count)=r.array(a);
            let expected=view.array(a);
            assert_eq!(ptr,expected.address);
            assert_eq!(ffi::and_range(a as u32,count as u64).unwrap(),expected.byte_len as u64,
                "array {} count {count} seed {seed}",a as u32);
            seen+=1;
        }
        assert_eq!(ffi::and_range(u32::MAX,1).unwrap(),view.header().byte_len as u64);
        seen+=1;
    }
    seen
}
