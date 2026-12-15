#[test]
fn lo_repro_diagnostics() {
    use crate::lo_generated_k::ffi as k;
    let mut buf=[0;256];
    let len=k::lo_process_repro_holder(&mut buf).unwrap();
    let actual=std::str::from_utf8(&buf[..len as usize]).unwrap();
    let e=serde_json::from_slice::<Holder>(br#"{"x":["\ud800",truX]}"#).err().unwrap();
    let expected=format!("{e}; remove the corrupt cache entry and retry");
    let max=k::lo_process_repro_config(u32::MAX as u64/4).unwrap();
    let next=k::lo_process_repro_config(u32::MAX as u64/4+1).unwrap();
    println!("Holder Rust {expected}\nHolder K {actual}\nConfiguration request {max} bytes, next size returns code {next}");
    assert_eq!((max,next),(4294967292,85));
    assert_ne!(actual,expected,"remove the Holder reproducer when corrected");
}
