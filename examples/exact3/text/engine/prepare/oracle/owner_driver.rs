#![allow(dead_code)]
mod binding { include!("binding.rs"); }
fn fresh()->binding::host::Session {
    let mut k=binding::host::Session::new(1).unwrap();
    k.create(0).unwrap();
    k
}
fn rows(bytes:&[u8])->Vec<Vec<u32>>{
    let mut words=bytes.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap()));
    let mut rows=vec![];
    while let Some(len)=words.next() {
        let row:Vec<_>=words.by_ref().take(len as usize).collect();
        assert_eq!(row.len(),len as usize);
        rows.push(row);
    }
    rows
}
#[no_mangle]
pub extern "C" fn test_prepare(extra:i32) { test_owner(extra!=0) }
