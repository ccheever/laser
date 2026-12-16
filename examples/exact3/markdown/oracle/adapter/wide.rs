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

fn stage(mut pos: usize, s: &str, w: &mut [u64]) -> u64 {
    let mut lines = 0;
    parts(s, |_, _, bytes| {
        let end = pos + bytes.len();
        lines += k::md_stage(bytes, &mut w[pos..end]).unwrap();
        pos = end;
    });
    lines
}

fn wide(op: u32, r: Range, mode: u32, s: &str, arg: &str, kinds: &str, faces: &str) -> Reply {
    let bank = u32::MAX as usize;
    let max = 128 * bank;
    let mut words = (8192 + 80 * s.len() + 64 * (arg.len() + kinds.len() + faces.len())).min(max);
    let split = [s, arg, kinds, faces].iter().any(|v| v.len() > bank);
    loop {
        let mut w = vec![0u64; words];
        let mut lines = 0;
        if split {
            let mut pos = 128;
            lines = stage(pos, s, &mut w);
            pos += s.len() + 9;
            for text in [arg, kinds, faces] {
                stage(pos, text, &mut w);
                pos += text.len();
            }
        }
        let mut chunks = w.chunks_mut(bank);
        let mut next = || chunks.next().unwrap_or_default();
        let status = if split {
            let mut a = u64::from(r.start);
            let mut b = u64::from(r.end);
            if op == 5 || op == 6 {
                a |= b << 32;
            }
            if op == 3 && mode & 4 != 0 {
                b = u64::MAX;
            }
            mx::mp_request(
                op.into(),
                a,
                b,
                s.len() as u64,
                lines,
                arg.len() as u64,
                kinds.len() as u64,
                faces.len() as u64,
                (mode & 3).into(), /*128 banks*/
            )
            .unwrap()
        } else if words <= 8 * bank {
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
        if split && !(op == 3 && mode & 4 != 0) && status == 0 {
            // K publishes the carry only for a non-ASCII Offset table.
            // Let the caller's actual overflow-checks setting handle it.
            apply_carry(w[55]);
        }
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
