// Loan disjoint chunks of a fresh zeroed allocation. The K directory uses
// absolute word offsets, including when the result spans several chunks.
mod mw {
    include!(concat!(env!("D"), "/k/mw.rs"));
}
mod mx {
    include!(concat!(env!("D"), "/k/mx.rs"));
}
#[link(name = "mw", kind = "static")]
#[link(name = "mx", kind = "static")]
extern "C" {}

fn wide(op: u32, r: Range, mode: u32, s: &str, arg: &str, kinds: &str, faces: &str) -> Reply {
    let bank = u32::MAX as usize;
    let max = 128 * bank;
    let mut words = (8192 + 80 * s.len() + 64 * (arg.len() + kinds.len() + faces.len())).min(max);
    loop {
        let mut w = vec![0u64; words];
        let mut chunks = w.chunks_mut(bank);
        let mut next = || chunks.next().unwrap_or_default();
        let status = if words <= 8 * bank {
            mw::mw_request(
                op.into(),
                r.start.into(),
                r.end.into(),
                s.as_bytes(),
                arg.as_bytes(),
                kinds.as_bytes(),
                faces.as_bytes(),
                mode.into(), /*8 banks*/
            )
            .unwrap()
        } else {
            mx::mx_request(
                op.into(),
                r.start.into(),
                r.end.into(),
                s.as_bytes(),
                arg.as_bytes(),
                kinds.as_bytes(),
                faces.as_bytes(),
                mode.into(), /*128 banks*/
            )
            .unwrap()
        };
        match status {
            0 => {
                let out = w[w[2] as usize..w[0] as usize]
                    .iter()
                    .map(|&x| u8::try_from(x).unwrap())
                    .collect();
                return Reply::Large(String::from_utf8(out).unwrap());
            }
            1 if words < max => words = (2 * words).max(w[0] as usize).min(max),
            1 => return Reply::Refused,
            _ => panic!("md request {op} status {status}"),
        }
    }
}
