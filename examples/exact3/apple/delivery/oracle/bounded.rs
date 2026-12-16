// Link the same fixture and public calls to stock and mixed libraries.
// A zero-filled allocation is lazy on both audit targets. Neither host
// needs to touch its pages when the serialized length is over the limit.
include!(concat!(env!("RUST_TREE"), "/apple/delivery/tests/delivery_host.rs"));

fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let base = current_unix_secs() - 120;
    let cfg = make_config(tmp.path(), &tmp.path().join("embedded"), &Keys::generate(), base, b"plan-v1");
    let huge = (1usize << 32) + 1;
    let data = vec![0u8; huge];
    unsafe {
        let live = exact_delivery_open(cfg.as_ptr(), cfg.len());
        let dead = exact_delivery_open(std::ptr::null(), 0);
        assert!(last_error_string(live).is_empty());
        assert!(!last_error_string(dead).is_empty());
        for (op,limit) in [(7,64<<20),(4,256<<10)] {
            for n in [huge,huge-1,huge-2,limit+1,limit,limit-1,131073,65537,65536,65535,1,0] {
                for (h,clock) in [(live,base),(live,0),(dead,base)] {
                    let mut out = data.as_ptr();
                    let mut len = 1;
                    let ok = if op==7 {
                        exact_delivery_apply_update(h,data.as_ptr(),n,clock)
                    } else {
                        let ok=exact_delivery_stage_metadata(h,data.as_ptr(),n,clock,&mut out,&mut len);
                        assert!(out.is_null() && len==0);
                        ok
                    };
                    assert!(!ok);
                    let error = last_error_string(h);
                    assert!(!error.is_empty());
                    if n>limit && h==live && clock!=0 {
                        assert_eq!(error,exact_delivery::Error::OversizedMetadata {bytes:n,limit}.to_string());
                    }
                    println!("{op} {n} {} {clock_ok} {error:?}",h==live,clock_ok=clock!=0);
                }
            }
        }
        exact_delivery_close(dead);
        exact_delivery_close(live);
    }
}
