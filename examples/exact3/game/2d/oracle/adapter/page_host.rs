// Native tests use a thread-local packet handle. The Wasm host owns the
// allocation for the page lifetime and receives a checked linear address.
#[cfg(test)]
thread_local! { static OUTPUT: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) }; }
fn packet(op:u32, body:Vec<u8>)->u32 {
    let n=k::g2_packet_size(op, u32::try_from(body.len()).unwrap()).unwrap();
    assert_ne!(n,0);
    let mut bytes=vec![0;usize::try_from(n).unwrap()];
    assert!(k::g2_frame_packet(&body,&mut bytes).unwrap());
    #[cfg(test)] {
        assert!(OUTPUT.replace(Some(bytes)).is_none());
        1
    }
    #[cfg(not(test))] {
        u32::try_from(Box::leak(bytes.into_boxed_slice()).as_ptr() as usize).expect("packet address exceeds wasm32")
    }
}
#[cfg(test)]
fn compare(handle:u32, expected:Vec<u8>) {
    assert_eq!(handle,1);
    let bytes=OUTPUT.take().unwrap();
    assert_eq!(&bytes[..4],&u32::try_from(expected.len()).unwrap().to_le_bytes());
    assert_eq!(&bytes[4..],expected);
}
