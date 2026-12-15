#[test]
fn lo_repro_diagnostics() {
    use crate::lo_generated_k::ffi as k;
    let mut buf=[0;256];
    let len=k::lo_process_repro_holder(&mut buf).unwrap();
    let actual=std::str::from_utf8(&buf[..len as usize]).unwrap();
    let e=serde_json::from_slice::<Holder>(br#"{"x":["\ud800",truX]}"#).err().unwrap();
    let expected=format!("{e}; remove the corrupt cache entry and retry");
    let syntax="a=".parse::<toml::Table>().unwrap_err();
    let code=k::lo_process_repro_config().unwrap();
    println!("Holder Rust {expected}\nHolder K {actual}\nTOML Rust {syntax}\nTOML K {code}");
    assert_eq!(code,-83);
    assert_ne!(actual,expected,"remove the Holder reproducer when corrected");
}
