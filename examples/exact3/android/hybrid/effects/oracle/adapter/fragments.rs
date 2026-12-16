// K chooses field width, publication order, error and chunk size.
// Rust lends each window and materializes the contiguous Vec result.
fn pieces(meta: &[u64], mut data: &[u8], requests: bool) -> Result<Vec<u8>, String> {
    let mut cursor = [if requests { 2 } else { 0 }, 0, 0, 0];
    let mut frame = Vec::new();
    let mut err = [0; 128];
    let mut page = [0; 4096];
    for &word in meta {
        loop {
            let payload = cursor[3] != 0;
            let source = &data[..data.len().min(page.len())];
            let n = k::ah_http_piece(&mut cursor, word, source, &mut page, &mut err).unwrap();
            if n < 0 {
                assert!(n <= -3);
                return Err(String::from_utf8(err[..(-3 - n) as usize].to_vec()).unwrap());
            }
            assert!(n > 0);
            frame.extend_from_slice(&page[..n as usize]);
            if payload {
                data = &data[n as usize..];
            }
            if cursor[3] == 0 {
                break;
            }
        }
    }
    assert!(data.is_empty() && cursor[0] == 9);
    Ok(frame)
}
