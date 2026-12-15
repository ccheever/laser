use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
fn main() {
    let mut count = 0;
    let mut wrong = 0;
    for size in 0..=8 {
        for mut i in 0..4usize.pow(size) {
            let bytes = (0..size)
                .map(|_| {
                    let byte = b"a./\xff"[i % 4];
                    i /= 4;
                    byte
                })
                .collect::<Vec<_>>();
            let input = Path::new(OsStr::from_bytes(&bytes));
            let rust = input.with_extension("stage");
            let mut dst = [0; 32];
            let n = fh_k::fh_stage_path(&bytes, &mut dst).unwrap();
            let k = Path::new(OsStr::from_bytes(&dst[..n as usize]));
            if k.as_os_str() != rust.as_os_str() {
                if wrong < 20 {
                    println!("{input:?} {k:?} {rust:?}")
                }
                wrong += 1;
            }
            let len = fh_k::fh_parent_len(&bytes).unwrap();
            let parent = (len != u32::MAX).then(|| OsStr::from_bytes(&bytes[..len as usize]));
            if parent != input.parent().map(Path::as_os_str) {
                if wrong < 20 {
                    println!("parent {input:?} {parent:?} {:?}", input.parent());
                }
                wrong += 1;
            }
            count += 1;
        }
    }
    println!("cases {count} different {wrong}");
    assert_eq!(wrong, 0);
}
