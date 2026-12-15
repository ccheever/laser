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
fn main() {
    println!("{}",compare!(exact_core_scene)+compare!(exact_scene));
}
