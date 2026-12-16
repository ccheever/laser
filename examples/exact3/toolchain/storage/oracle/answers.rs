// Native result controls use the library and binding signatures built
// for the Unix adapter. The NT calls consume modeled input only.
#![allow(dead_code, unused_imports)]
mod xtc;
use xtc::*;
fn main() {
    let mut keys = [0; 64];
    let mut header = [0; 2];
    let mut ends = [0; 1];
    let mut seen = [0; 3];
    let mut span = [0; 2];
    assert_eq!(xtc_place_add(&mut header,&mut keys,&mut ends,&mut seen,b"abc",true,7,8).unwrap(), true, "xtc_place_add");
    assert_eq!(xtc_place_get(&header,&ends,&seen,0,&mut span).unwrap(), 1, "xtc_place_get");
    assert_eq!(span, [0,3]);
    assert_eq!(xtc_recheck_step(0,true,&seen,&mut [0;5],&[]).unwrap(), 2, "xtc_recheck_step");
    assert_eq!(xtc_resolve_step(0,b"",b"",&mut [0;6],&mut [],&[]).unwrap(), 1, "xtc_resolve_step");
    let mut job = [0;32];
    job[25] = 1;
    assert_eq!(xtc_storage_step(0,b"\x05\0\0\0\0\0\0\0\0dir",&mut job,&mut [],&[]).unwrap(), 2, "xtc_storage_step");
    assert_eq!(job[16], 1);
    let mut scratch = [0; 64];
    let mut meta = [0;8];
    let mut rows = [0;10];
    let mut order = [0;1];
    let marker = br#"["h",7,{"a":[1,493,[-1,2],[3,4],5,6]}]"#;
    assert_eq!(xtc_marker_decode(marker,&mut scratch,&mut keys,&mut meta,&mut rows,&mut order).unwrap(), true, "xtc_marker_decode");
    assert_eq!(meta[7], 1);
    assert_eq!(xtc_cache_walk(0,false,b"",&mut [0;16],&[],&mut keys,&mut rows,&mut order).unwrap(), 1, "xtc_cache_walk");
    assert_eq!(xtc_cache_fast(b"h",b"h",&rows[2..],&rows[2..]).unwrap(), true, "xtc_cache_fast");
    assert_eq!(xtc_admit_step(0,b"h",b"",b"",b"",&mut [0;9],&[]).unwrap(), 1, "xtc_admit_step");
    assert_eq!(xtc_win_step(0,0,1,33,b"child",&mut [0;32],&[]).unwrap(), 2, "xtc_win_step");
    assert_eq!(xtc_win_entered_step(0,false,b"/a",1,&mut [0;32],&mut [],&[]).unwrap(), 1, "xtc_win_entered_step");
    assert_eq!(xtc_winwrite_step(0,1,b"a",1,&mut [0;32],&[]).unwrap(), 1, "xtc_winwrite_step");
    let mut stamp = [0;8];
    assert_eq!(xtc_win_stamp(b"a.EXE",12,77,9,-1,0,&mut stamp).unwrap(), true, "xtc_win_stamp");
    assert_eq!(stamp[1], 73);
    assert_eq!(stamp[3], 999999900);
    let mut read = [0;32];
    read[10]=1;
    read[11]=5;
    read[13]=marker.len() as u64;
    assert_eq!(xtc_win_complete(&read,marker,&mut scratch,&mut keys,&mut meta,&mut rows,&mut order).unwrap(), true, "xtc_win_complete");
}
