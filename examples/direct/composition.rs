//! @ref LLP 0048.000#revision — independent table and ABI controls.
//! Built by positions.rs with --cfg composition.
use super::{Gather, k, rust};

mod prior {
    include!(env!("PRIOR_ABI"));
}
mod forced {
    include!(env!("FORCED_ABI"));
}
mod composed {
    include!(env!("COMPOSED_ABI"));
}
mod forcecomp {
    include!(env!("FORCECOMP_ABI"));
}

// Match the two slice descriptors and status/output boundary.
// Only the conversion from live borrowed descriptors needs unsafe.
// Keep all arithmetic and indexing checks inside the Rust reader.
#[inline(never)]
unsafe extern "C" fn boundary(g: k::LaserSlice<u32>, v: k::LaserSlice<u64>, out: &mut u64) -> u32 {
    let (graph, values) = unsafe {
        (
            std::slice::from_raw_parts(g.ptr, g.len as usize),
            std::slice::from_raw_parts(v.ptr, v.len as usize),
        )
    };
    *out = rust::digest(graph, values).unwrap_or(u64::MAX);
    0
}

fn external(graph: &[u32], values: &[u64]) -> u64 {
    let mut out = 0;
    let slice = k::LaserSlice {
        ptr: graph.as_ptr(),
        len: graph.len().try_into().unwrap(),
    };
    let column = k::LaserSlice {
        ptr: values.as_ptr(),
        len: values.len().try_into().unwrap(),
    };
    // Both descriptors come from live Rust borrows for the entire call.
    assert_eq!(unsafe { boundary(slice, column, &mut out) }, 0);
    out
}

pub(super) fn variants() -> [Gather; 6] {
    if cfg!(time_returned) {
        return [
            |g, v| composed::returned(g, v).unwrap(),
            |g, v| k::indexed(g, v).unwrap(),
            |g, v| forcecomp::returned(g, v).unwrap(),
            |g, v| rust::digest(g, v).unwrap_or(u64::MAX),
            external,
            |g, v| composed::returned(g, v).unwrap(),
        ];
    }
    [
        |g, v| k::indexed(g, v).unwrap(),
        |g, v| prior::indexed(g, v).unwrap(),
        |g, v| forced::indexed(g, v).unwrap(),
        |g, v| rust::digest(g, v).unwrap_or(u64::MAX),
        external,
        |g, v| k::indexed(g, v).unwrap(),
    ]
}

fn ordered(g: &[u32], v: &[u64], stride: usize) -> Option<u64> {
    let (rows, tail) = g.as_chunks::<4>();
    if !tail.is_empty() || rows.len() != v.len() {
        return None;
    }
    let mut state = 1u64;
    for row in rows.iter().rev() {
        for &index in &row[..2] {
            state = state.wrapping_mul(33);
            if index != u32::MAX {
                let pos = index as usize;
                if pos % stride != 0 {
                    return None;
                }
                state ^= *v.get(pos / stride)?;
            }
        }
    }
    Some(state)
}

pub(super) fn check(g: &[u32], v: &[u64], want: Option<u64>) {
    let expected = want.unwrap_or(u64::MAX);
    for f in variants() {
        assert_eq!(f(g, v), expected);
    }
    assert_eq!(composed::returned(g, v).unwrap(), expected);
    assert_eq!(forcecomp::returned(g, v).unwrap(), expected);

    let target = ordered(g, v, 4).unwrap_or(u64::MAX);
    assert_eq!(composed::word_order(g, v).unwrap(), target);
    assert_eq!(forcecomp::word_order(g, v).unwrap(), target);
    // Also evaluate raw malformed rows independently of the converter.
    let unscaled = ordered(g, v, 1).unwrap_or(u64::MAX);
    assert_eq!(composed::row_order(g, v).unwrap(), unscaled);
    assert_eq!(forcecomp::row_order(g, v).unwrap(), unscaled);
    let mut rows = g.to_vec();
    for row in rows.chunks_exact_mut(4) {
        for item in &mut row[..2] {
            if *item != u32::MAX {
                *item = if *item % 4 == 0 {
                    *item / 4
                } else {
                    u32::MAX - 1
                };
            }
        }
    }
    assert_eq!(composed::row_order(&rows, v).unwrap(), target);
    assert_eq!(forcecomp::row_order(&rows, v).unwrap(), target);
}
