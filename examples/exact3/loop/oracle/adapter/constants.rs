#![allow(dead_code)]
include!(env!("LOOP_ABI"));

fn main() {
    let mut job = [0; 9];
    assert_eq!(ffi::lo_schedule_defaults(&mut job).unwrap(), 9);
    let len = ffi::lo_schedule_early_name(&mut []).unwrap();
    let mut name = vec![0; len as usize];
    assert_eq!(ffi::lo_schedule_early_name(&mut name).unwrap(), len);
    println!("pub(super) const EARLY_TARGETS: usize = {};", job[6]);
    println!(
        "pub(crate) const EARLY_TARGET: &str = {:?};",
        String::from_utf8(name).unwrap()
    );
}
