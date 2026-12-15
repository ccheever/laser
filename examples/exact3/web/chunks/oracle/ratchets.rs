use reference::*;

fn emit(chunk: usize, input: &[(bool, usize)]) {
    let spans: Vec<_> = input
        .iter()
        .map(|&(nested, bytes)| FunctionSpan { nested, bytes })
        .collect();
    let (rc, fields) = match reference::check_chunk_ratchets(chunk, &spans) {
        Ok(p) => (p as i64, [0; 4]),
        Err(ChunkRatchetError::UnHoistedNestedClosure { bytes, limit }) => {
            (-4, [0, bytes, 0, limit])
        }
        Err(ChunkRatchetError::BodySpanRatioExceeded {
            nested_bytes,
            chunk_bytes,
            limit_percent,
        }) => (-4, [1, nested_bytes, chunk_bytes, limit_percent]),
    };
    print!("{chunk} {rc}");
    for f in fields {
        print!(" {f}");
    }
    for s in spans {
        print!(" {} {}", s.nested as u8, s.bytes);
    }
    println!();
}

fn main() {
    println!(
        "{} {} {} {}",
        CONTEXT, HOIST_THRESHOLD_BYTES, MAX_BODY_SPAN_RATIO_PERCENT, MAX_SPECIALIZED_BODY_BYTES
    );
    harvested_ratchets();
    emit(usize::MAX, &[(true, 4095)]);
    emit(1, &[(false, usize::MAX), (true, usize::MAX), (true, 4096)]);
    emit(0, &[]);
    for n in [0, 1, 2, 3, 4, 100, 101] {
        let boundary = n.max(1) * 225 / 100;
        for v in [boundary - 1, boundary, boundary + 1, 4095, 4096, 4097] {
            emit(n, &[(true, v)]);
        }
    }
    let mut state = 1791u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state as usize
    };
    for _ in 0..24 {
        let spans: Vec<_> = (0..next() % 8)
            .map(|_| (next() & 8 != 0, next() % 4750))
            .collect();
        emit(next() % 12000, &spans);
    }
}

fn check_chunk_ratchets(chunk: usize, spans: &[FunctionSpan]) -> Result<usize, ChunkRatchetError> {
    let input: Vec<_> = spans.iter().map(|s| (s.nested, s.bytes)).collect();
    emit(chunk, &input);
    reference::check_chunk_ratchets(chunk, spans)
}
