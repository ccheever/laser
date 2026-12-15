use crate::k::*;
impl Reading {
    pub fn of(phases: &[(String, u64)], changes: &[usize], bytes: usize) -> Self {
        let d = crate::drive::reading(phases);
        assert_eq!(d[6] & 2, 0, "no subject has a layout entry");
        assert_eq!(d[9] as usize, changes.len(), "a count for each attempt");
        Self {
            work: d[7] as f64,
            input: d[0] as f64,
            acknowledge: d[3] as f64,
            revisions: d[8] as usize,
            bytes,
            attempts: d[10..]
                .chunks_exact(2)
                .zip(changes)
                .map(|(p, &changed)| Attempt {
                    instructions: p[0] as f64,
                    blocked: p[1] != 0,
                    changed,
                })
                .collect(),
        }
    }
}
pub fn growths(law: Law, reads: &[f64]) -> Vec<(usize, usize, f64, f64)> {
    (1..4)
        .map(|i| {
            let a = cc_base(law as u32, i).unwrap();
            (
                cc_size(a).unwrap() as usize,
                cc_size(i).unwrap() as usize,
                reads[i as usize] / reads[a as usize],
                cc_bound(law as u32).unwrap(),
            )
        })
        .collect()
}
fn why(x: f64, bound: f64) -> String {
    let mut d = [0; 1024];
    let code = ec_law(x, bound, false, 0.).unwrap();
    let n = ec_error(code, x.to_bits(), bound.to_bits(), &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
pub fn judge(name: &str, law: Law, reads: &[f64]) -> Vec<String> {
    let g = growths(law, reads);
    println!("LAW core {name} {} judged {g:?}", reads[3] / reads[0]);
    g.into_iter()
        .filter_map(|(a, b, x, bound)| {
            let msg = why(x, bound);
            (!msg.is_empty()).then(|| format!("{name} from {a} to {b}: {msg}"))
        })
        .collect()
}
fn run(
    name: &str,
    l: Law,
    allowance: f64,
    reads: &[Reading],
    shown: bool,
    notes: bool,
    whole: bool,
) -> Vec<String> {
    let mut r = vec![];
    for v in reads {
        r.extend([
            v.work.to_bits(),
            v.input.to_bits(),
            v.acknowledge.to_bits(),
            v.bytes as u64,
            v.revisions as u64,
            v.attempts.len() as u64,
        ]);
        for a in &v.attempts {
            r.extend([a.instructions.to_bits(), a.changed as u64, a.blocked as u64]);
        }
    }
    let mut d = vec![0; 5 * (14 + 3 * reads[0].attempts.len())];
    let len = cc_judge(l as u32, allowance, notes, whole, shown, &r, &mut d).unwrap();
    d[..len as usize]
        .chunks_exact(5)
        .map(|p| {
            let i = p[1] as usize;
            let b = SIZES[i];
            let (x, y) = (p[3], p[4]);
            let label = match p[0] {
                0 => String::new(),
                1 => " input".into(),
                2 => " acknowledge".into(),
                3 => return format!("{name} take at {b}: {x} blocked takes beside {y} revisions"),
                4 => {
                    return format!(
                        "{name} take: {x} attempts at {} and {y} at {b}, or others",
                        SIZES[0]
                    )
                }
                6 => format!(" blocked take {}", p[2]),
                _ => format!(" take {}", p[2]),
            };
            let law = if p[0] >= 6 { 0 } else { l as u32 };
            let a = SIZES[cc_base(law, i as u32).unwrap() as usize];
            let msg = why(
                f64::from_bits(y) / f64::from_bits(x),
                cc_bound(law).unwrap(),
            );
            format!("{name}{label} from {a} to {b}: {msg}")
        })
        .collect()
}
pub fn brackets(name: &str, l: Law, allowance: f64, r: &[Reading], shown: bool) -> Vec<String> {
    run(name, l, allowance, r, shown, false, false)
}
pub fn rows_laws(n: usize) -> Vec<(Subject, Op, Law)> {
    (0..24)
        .map(|i| {
            let (t, op) = Op::row(n, i);
            (
                [
                    Subject::Rows,
                    Subject::Scroll,
                    Subject::List,
                    Subject::Window,
                    Subject::Parent,
                ][(t & 255) as usize],
                op,
                [Law::Flat, Law::Residual, Law::Bulk][((t >> 16) & 255) as usize],
            )
        })
        .collect()
}
pub fn rows_name(s: Subject, op: Op, n: usize) -> String {
    op.named(n, s as u32)
}
pub fn rows_whole(op: Op, r: &Reading) -> f64 {
    cc_whole(op.tag().0, r.work, r.bytes as u64).unwrap()
}
pub fn judge_rows(mut read: impl FnMut(Subject, Op, usize) -> Reading) -> Vec<String> {
    let laws = SIZES.map(rows_laws);
    let mut out = vec![];
    for (i, &(s, op, l)) in laws[0].iter().enumerate() {
        let reads: Vec<_> = SIZES
            .iter()
            .zip(&laws)
            .map(|(&n, m)| read(m[i].0, m[i].1, n))
            .collect();
        let shown = Op::row(SIZES[0], i as u32).0 & (1 << 24) != 0;
        out.extend(run(
            &rows_name(s, op, SIZES[0]),
            l,
            DECODE,
            &reads,
            shown,
            false,
            true,
        ));
    }
    out
}
pub fn judge_notes(mut read: impl FnMut(usize, usize) -> Reading) -> Vec<String> {
    let mut out = vec![];
    for (i, name, _) in NOTES {
        let law = [Law::Flat, Law::Residual, Law::Bulk][cc_turn((i - 1) as u32).unwrap() as usize];
        out.extend(run(
            name,
            law,
            NOTES_DECODE,
            &SIZES.map(|n| read(i, n)),
            true,
            true,
            true,
        ));
    }
    out
}
