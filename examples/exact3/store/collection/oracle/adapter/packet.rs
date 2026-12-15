fn packet(a: &View, b: &View) -> Vec<u8> {
    use crate::storage::RecordLoan;
    fn part(data: &mut Vec<u8>, bytes: &[u8]) {
        data.extend(
            u32::try_from(bytes.len())
                .expect("bounded view")
                .to_be_bytes(),
        );
        data.extend(bytes);
    }
    // Scratch lives for one diff. No row or position outlives its loan.
    let mut loan = RecordLoan::default();
    let mut heap = vec![0; 256];
    let mut wire = vec![0; 1024];
    let mut bytes = vec![];
    for (pos, r) in a.rows.iter().chain(b.rows.iter()) {
        part(&mut bytes, &r.key);
        part(&mut bytes, pos);
        for location in [true, false] {
            if location {
                loan.load_location(&r.value.at);
            } else {
                loan.load_row(&r.value.row);
            }
            loop {
                let code = if location {
                    col_boundary::col_frame(&loan.meta, &loan.bytes, false, &mut heap, &mut wire)
                } else {
                    col_boundary::col_primary_encode(
                        &loan.meta,
                        &loan.bytes,
                        true,
                        false,
                        &mut heap,
                        &mut wire,
                    )
                }
                .unwrap();
                match code {
                    0 => {
                        part(&mut bytes, &wire[..heap[6] as usize]);
                        break;
                    }
                    13 => {
                        heap.resize(2 * heap.len(), 0);
                        wire.resize(2 * wire.len(), 0);
                    }
                    _ => panic!("invalid held value {code}"),
                }
            }
        }
    }
    bytes
}
