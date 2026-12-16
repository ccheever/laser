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

// The only persistent host values here are zeroed backing pages. K owns
// the directory, continuation, page number and output interval.
fn paged(op: u32, fields: [&str; 4], plan: &[u64; 9]) -> Reply {
    let width = plan[0] as usize;
    let mut pages = Vec::<Vec<u64>>::new();
    fn loan(pages: &mut Vec<Vec<u64>>, index: usize, width: usize) -> &mut [u64] {
        if pages.len() <= index {
            pages.resize_with(index + 1, Vec::new);
        }
        if pages[index].is_empty() {
            pages[index].resize(width, 0);
        }
        &mut pages[index]
    }
    let mut lines = 0;
    for (i, text) in fields.iter().enumerate() {
        let mut offset = plan[4 + i] as usize;
        let mut remaining = text.as_bytes();
        while !remaining.is_empty() {
            let page = loan(&mut pages, offset / width, width);
            let slice = &mut page[offset % width..];
            let n = remaining.len().min(slice.len());
            let count = k::md_stage(&remaining[..n], &mut slice[..n]).unwrap();
            if i == 0 {
                lines += count;
            }
            offset += n;
            remaining = &remaining[n..];
        }
    }
    let [s, arg, kinds, faces] = fields;
    let mut state = vec![0; pg::pg_words().unwrap() as usize];
    assert_eq!(
        pg::pg_begin(
            op.into(),
            plan[1],
            plan[2],
            s.len() as u64,
            lines,
            arg.len() as u64,
            kinds.len() as u64,
            faces.len() as u64,
            plan[3],
            &mut state
        )
        .unwrap(),
        0
    );
    loop {
        let page = loan(&mut pages, state[131] as usize, width);
        match pg::pg_step(&mut state, page).unwrap() {
            0 => break,
            1 => continue,
            status => panic!("paged call {status}"),
        }
    }
    assert_eq!(state[132], 0);
    if plan[8] != 0 {
        apply_carry(state[55]);
    }
    let bytes = (state[2] as usize..state[0] as usize)
        .map(|i| u8::try_from(pages[i / width][i % width]).unwrap())
        .collect();
    Reply::Large(String::from_utf8(bytes).unwrap())
}

fn wide(op: u32, r: Range, mode: u32, s: &str, arg: &str, kinds: &str, faces: &str) -> Reply {
    let mut plan = [0u64; 9];
    let mut minimum = 0;
    loop {
        let kind = pg::pg_plan(
            op,
            r.start,
            r.end,
            mode,
            s.len() as u64,
            arg.len() as u64,
            kinds.len() as u64,
            faces.len() as u64,
            BANK as u32,
            plan[0],
            minimum,
            &mut plan,
        )
        .unwrap();
        if kind == 4 {
            return paged(op, [s, arg, kinds, faces], &plan);
        }
        let mut w = vec![0u64; plan[0] as usize];
        let mut lines = 0;
        if kind == 3 {
            lines = stage(plan[4] as usize, s, &mut w);
            for (offset, text) in plan[5..8].iter().zip([arg, kinds, faces]) {
                stage(*offset as usize, text, &mut w);
            }
        }
        let mut chunks = w.chunks_mut(BANK);
        let mut next = || chunks.next().unwrap_or_default();
        let status = match kind {
            1 => mw::mw_request(
                op.into(),
                plan[1],
                plan[2],
                s.as_bytes(),
                arg.as_bytes(),
                kinds.as_bytes(),
                faces.as_bytes(),
                plan[3], /*8 banks*/
            )
            .unwrap(),
            2 => mx::mx_request(
                op.into(),
                plan[1],
                plan[2],
                s.as_bytes(),
                arg.as_bytes(),
                kinds.as_bytes(),
                faces.as_bytes(),
                plan[3], /*128 banks*/
            )
            .unwrap(),
            3 => mx::mp_request(
                op.into(),
                plan[1],
                plan[2],
                s.len() as u64,
                lines,
                arg.len() as u64,
                kinds.len() as u64,
                faces.len() as u64,
                plan[3], /*128 banks*/
            )
            .unwrap(),
            _ => unreachable!(),
        };
        match status {
            0 => {
                if kind == 3 && plan[8] != 0 {
                    apply_carry(w[55]);
                }
                let out = w[w[2] as usize..w[0] as usize]
                    .iter()
                    .map(|&x| u8::try_from(x).unwrap())
                    .collect();
                return Reply::Large(String::from_utf8(out).unwrap());
            }
            1 => minimum = w[0],
            _ => panic!("md request {op} status {status}"),
        }
    }
}
