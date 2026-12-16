extern crate exact_apple_session;
// The two otherwise similar scene schemas number their public tables
// differently. Compare with each linked provider, including unknown tags.
macro_rules! compare {
    ($scene:ident) => {{
        use $scene::{Kind,Role,Host};
        let canvas = Kind::Canvas as u32;
        let mut count = 0;
        for desktop in [false,true] {
            let host = if desktop {Host::Appkit} else {Host::Uikit};
            for tag in (0..=100).chain([u32::MAX]) {
                let kind = Kind::of(tag).is_some_and(|v| v.presented(host));
                let role = Role::of(tag).is_some_and(|v| v.presented(host));
                let call = |rects:&[u32],roles:&[u32]| {
                    shot::ffi::apple_snapshot_presentation(rects,roles,desktop,false,canvas,
                        cfg!(exact_native),cfg!(exact_scene_admission)).unwrap()
                };
                assert_eq!(call(&[tag,0,0,0,0],&[]),if kind {0}else{1},"kind {canvas} {desktop} {tag}");
                assert_eq!(call(&[],&[0,tag]),if role {0}else{(1u64<<32)+1},"role {canvas} {desktop} {tag}");
                let ordinal = shot::ffi::apple_snapshot_ordinal(tag,canvas).unwrap();
                assert_eq!(ordinal==7, tag==Role::Alertdialog as u32);
                count+=3;
            }
        }
        count
    }};
}
// The same C signatures are generated twice, with different table
// ordinals and reserved slots. Check addresses while their owner is live.
macro_rules! loans {
    ($scene:ident, $api:ident) => {{
        use $scene::{Array, Revision};
        let mut frame = Box::new(Revision::default());
        frame.children.extend([17, 39, 2]);
        frame.utf8.extend_from_slice("loan 🦋".as_bytes());
        let owner = Box::into_raw(frame);
        let raw = owner.cast();
        let mut cases = 0;
        unsafe {
            assert_eq!($api::exact_revision_header(raw), &(*owner).header as *const _);
            for i in (0..=Array::Replaces as u32+1).chain([u32::MAX]) {
                let mut count = usize::MAX;
                let p = $api::exact_revision_rows(raw, i, &mut count);
                let want = Array::of(i).map(|a| (*owner).array(a)).unwrap_or((std::ptr::null(),0));
                assert_eq!((p.cast(),count),want,"array {i}");
                cases += 1;
            }
            $api::exact_revision_release(raw);
            $api::exact_revision_release(std::ptr::null_mut());
        }
        cases
    }};
}
fn main() {
    use exact_apple_images::revision as images;
    println!("{} {}",loans!(exact_core_scene,exact_apple_session),loans!(exact_scene,images));
    println!("{}",compare!(exact_core_scene)+compare!(exact_scene));
}
