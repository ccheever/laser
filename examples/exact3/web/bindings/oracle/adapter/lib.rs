// Loan lengths in the K ABI are u32. Visit the final representable
// size once, even when a doubling would skip it. Never retry it.
pub fn next_capacity(n: usize) -> Option<usize> {
    let next = n.saturating_mul(2).max(1).min(u32::MAX as usize);
    (next > n).then_some(next)
}

pub mod k {
    include!(env!("BINDINGS"));
}

pub fn emit(op: u32, flags: u32, source: &str) -> Result<String, String> {
    let mut status = [9];
    let mut dst = vec![0; source.len() + 256];
    loop {
        let size =
            k::web_bindings_emit(op, flags, source.as_bytes(), &mut status, &mut dst).unwrap();
        if size == -1 {
            dst.resize(next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(usize::try_from(size).unwrap());
        let text = String::from_utf8(dst).unwrap();
        return match status[0] {
            0 => Ok(text),
            5 => Err(text),
            _ => panic!("unexpected binding status"),
        };
    }
}
pub use k::*;

pub fn extended(
    op: u32,
    flags: u32,
    source: &str,
    pins: &str,
    placement: &str,
    nodes: u32,
    slots: u32,
) -> Result<String, String> {
    let mut status = [9];
    let mut dst = vec![0; source.len() + 4096];
    loop {
        let size = match op {
            12 => k::web_bindings_dom(
                source.as_bytes(),
                pins.as_bytes(),
                placement.as_bytes(),
                flags,
                &mut status,
                &mut dst,
            ),
            13 => k::web_bindings_scope_runtime(
                source.as_bytes(),
                flags,
                nodes,
                slots,
                &mut status,
                &mut dst,
            ),
            _ => unreachable!(),
        }
        .unwrap();
        if size == -1 {
            dst.resize(next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(usize::try_from(size).unwrap());
        let text = String::from_utf8(dst).unwrap();
        return match status[0] {
            0 => Ok(text),
            5 => Err(text),
            _ => panic!("unexpected status"),
        };
    }
}
