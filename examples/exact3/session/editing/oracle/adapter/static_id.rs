fn edit_static_id<'a>(
    p: &[u32],
    bytes: &[u8],
    node: u32,
    call: u32,
    heap: &'a mut Vec<u8>,
) -> Option<&'a [u8]> {
    loop {
        let n = heap.len();
        match k::ses_edit_static_id(
            p,
            bytes,
            node,
            call,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            heap,
        )
        .unwrap()
        {
            u64::MAX => {
                assert!(n < u32::MAX as usize);
                heap.resize(n.saturating_mul(2).min(u32::MAX as usize), 0);
            }
            0 => return None,
            code => {
                let at = code as u32 as usize;
                return Some(&heap[at..at + (code >> 32) as usize - 1]);
            }
        }
    }
}
