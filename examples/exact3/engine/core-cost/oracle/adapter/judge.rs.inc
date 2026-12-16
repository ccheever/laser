use crate::k::*;
impl Reading {
    pub fn of(phases: &[(String, u64)], changes: &[usize], bytes: usize) -> Self {
        let d = crate::drive::reading(phases, 3, Some(changes.len()));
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
                cc_ratio(reads[a as usize], reads[i as usize]).unwrap(),
                cc_bound(law as u32).unwrap(),
            )
        })
        .collect()
}
pub(crate) fn why(x: f64, bound: f64) -> String {
    let mut d = [0; 1024];
    let code = ec_law(x, bound, false, 0.).unwrap();
    let n = ec_error(code, x.to_bits(), bound.to_bits(), &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
fn message(name: &str, l: Law, p: &[u64]) -> String {
    // K copies the opaque name verbatim. Keep a one-byte placeholder
    // for a long prefix so an empty result still means no diagnostic.
    let long = name.len() > 1 << 20;
    let prefix = if long { &b"_"[..] } else { name.as_bytes() };
    let mut dst = vec![0; prefix.len() + 1024];
    let len = cc_verdict(prefix, l as u32, p, &mut dst).unwrap();
    assert_ne!(len, u32::MAX);
    dst.truncate(len as usize);
    if long && len != 0 {
        assert_eq!(dst[0], b'_');
        dst.splice(..1, name.bytes());
    }
    String::from_utf8(dst).unwrap()
}
fn print_reading(name: &str, l: Law, reads: &[f64]) {
    let g = growths(l, reads);
    println!(
        "LAW core {name} {} judged {g:?}",
        cc_ratio(reads[0], reads[3]).unwrap()
    );
}
pub fn judge(name: &str, law: Law, reads: &[f64]) -> Vec<String> {
    print_reading(name, law, reads);
    (1..4)
        .filter_map(|i| {
            let a = cc_base(law as u32, i).unwrap();
            let msg = message(
                name,
                law,
                &[
                    0,
                    u64::from(i),
                    0,
                    reads[a as usize].to_bits(),
                    reads[i as usize].to_bits(),
                ],
            );
            (!msg.is_empty()).then_some(msg)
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
    for v in reads.iter().take(SIZES.len()) {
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
    let mut d = vec![0; 5 * (20 + 5 * reads[0].attempts.len())];
    let len = cc_judge(l as u32, allowance, notes, whole, shown, true, &r, &mut d).unwrap();
    assert_ne!(len, u32::MAX, "invalid judge readings or output capacity");
    let mut values = [0.; 4];
    d[..len as usize]
        .chunks_exact(5)
        .filter_map(|p| {
            if p[0] < 10 {
                return Some(message(name, l, p));
            }
            let j = 2 * p[1] as usize;
            values[j] = f64::from_bits(p[3]);
            values[j + 1] = f64::from_bits(p[4]);
            if j == 2 {
                let law = cc_series_law(l as u32, p[0] as u32).unwrap();
                print_reading(
                    &message(name, l, p),
                    [Law::Flat, Law::Residual, Law::Bulk][law as usize],
                    &values,
                );
            }
            None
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
fn collect_groups(notes: bool, mut read: impl FnMut(u32, usize, u64) -> Reading) -> Vec<String> {
    let mut out = vec![];
    for i in 0.. {
        let t = cc_group(notes, i).unwrap();
        if t == 0 {
            break;
        }
        let mut dst = [0; 64];
        let len = cc_subject_name(notes, i, &mut dst).unwrap();
        let name = std::str::from_utf8(&dst[..len as usize]).unwrap();
        let law = [Law::Flat, Law::Residual, Law::Bulk][((t >> 16) & 255) as usize];
        let shown = t & (1 << 24) != 0;
        let readings = [0, 1, 2, 3].map(|j| read(i, cc_size(j).unwrap() as usize, t));
        out.extend(run(
            name,
            law,
            if notes { NOTES_DECODE } else { DECODE },
            &readings,
            shown,
            notes,
            true,
        ));
    }
    out
}
pub fn judge_rows(mut read: impl FnMut(Subject, Op, usize) -> Reading) -> Vec<String> {
    collect_groups(false, |i, n, _| {
        let (t, op) = Op::row(n, i);
        read(
            [
                Subject::Rows,
                Subject::Scroll,
                Subject::List,
                Subject::Window,
                Subject::Parent,
            ][(t & 255) as usize],
            op,
            n,
        )
    })
}
pub fn judge_notes(mut read: impl FnMut(usize, usize) -> Reading) -> Vec<String> {
    collect_groups(true, |_, n, t| read((t >> 32) as usize, n))
}
