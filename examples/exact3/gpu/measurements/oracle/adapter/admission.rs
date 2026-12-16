mod k {
    include!(env!("GM_ABI"));
}
use frame_bar::{grow, text, unpack};
use k::*;

struct Output {
    v: [u64; 102],
    words: [u64; 36],
    reasons: Vec<u8>,
    report: String,
}
const PAGE: usize = 65536;
fn line_bytes(line: &str) -> std::borrow::Cow<'_, [u8]> {
    let bytes = line.as_bytes();
    if u32::try_from(bytes.len()).is_ok() {
        return bytes.into();
    }
    reduce_line(bytes)
}
fn reduce_line(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    match gm_route(&bytes[..PAGE.min(bytes.len())]).unwrap() {
        1 => b"#".as_slice().into(),
        2 => {
            let mut compact = Vec::new();
            let mut buf = vec![0; PAGE];
            let mut state = 0;
            for part in bytes.chunks(PAGE) {
                let p = gm_decimal_page(part, state, &mut buf).unwrap();
                state = p.state;
                let next = compact.len().checked_add(p.written as usize).unwrap();
                u32::try_from(next).expect("irreducible field exceeds a K slice");
                compact.extend_from_slice(&buf[..p.written as usize]);
            }
            compact.into()
        }
        n if n >= 3 => bytes[..(n - 3) as usize].into(),
        _ => bytes.into(),
    }
}
fn streamed(record: &str, mode: u32) -> Output {
    let mut evidence = frame_bar::Evidence::default();
    let mut v = [0; 102];
    let mut rest = record;
    while !rest.is_empty() {
        let mut offset = 0;
        let (end, next) = loop {
            let bytes = rest.as_bytes();
            let part = &bytes[offset..][..PAGE.min(bytes.len() - offset)];
            let previous = if offset == 0 { 0 } else { bytes[offset - 1] };
            let split = gm_break(part, previous).unwrap();
            let n = usize::try_from(split & u64::from(u32::MAX)).unwrap();
            offset += n;
            if n < part.len() {
                break (offset - usize::try_from(split >> 32).unwrap(), offset + 1);
            }
            if offset == bytes.len() {
                break (offset, offset);
            }
        };
        let bytes = line_bytes(&rest[..end]);
        rest = &rest[next..];
        if !evidence.ingest(&bytes) && gm_time_row(&bytes, &mut v).unwrap() != 0 {
            panic!("{}", text(|d| gm_time_error(&bytes, cfg!(gm_checked), d)));
        }
    }
    gm_time_pairs(&mut v).unwrap();
    let mut words = [0; 36];
    let mut reasons = Vec::new();
    if mode == 2 || mode == 5 {
        for (slot, entry) in words.chunks_exact_mut(6).enumerate() {
            reasons.extend_from_slice(evidence.result(slot, entry).as_bytes());
        }
    }
    let mut d = vec![0; 2048];
    loop {
        let mut answer = v;
        let n = gm_publish(mode, &mut answer, &words, &reasons, &mut d).unwrap();
        if n == u64::from(u32::MAX) {
            grow(&mut d);
            continue;
        }
        return output(n, d, answer, words, reasons);
    }
}
fn admit(record: &str, mode: u32) -> Output {
    if record.len() > PAGE {
        return streamed(record, mode);
    }
    let source = record.as_bytes();
    let mut v = [0; 102];
    let mut words = [0; 36];
    let mut reasons = vec![0; 2048];
    let mut d = vec![0; 2048];
    loop {
        let n = gm_admit(
            &source,
            mode,
            cfg!(gm_checked),
            &mut v,
            &mut words,
            &mut reasons,
            &mut d,
        )
        .unwrap();
        if n == u32::MAX as u64 {
            grow(&mut d);
            grow(&mut reasons);
            continue;
        }
        return output(n, d, v, words, reasons);
    }
}
fn output(n: u64, mut d: Vec<u8>, v: [u64; 102], words: [u64; 36], reasons: Vec<u8>) -> Output {
    // gm_admit packs a one-bit panic flag above the report length.
    let len = usize::try_from(n & u64::from(u32::MAX)).unwrap();
    assert!(n >> 32 <= 1 && len <= d.len());
    d.truncate(len);
    let report = String::from_utf8(d).unwrap();
    if n >> 32 != 0 {
        panic!("{}", report)
    }
    return Output {
        v,
        words,
        reasons,
        report,
    };
}
fn lines(s: &str) -> Vec<String> {
    s.lines().map(str::to_owned).collect()
}
fn pairs<const N: usize>(o: Output) -> ([Reading<N>; 3], Vec<String>) {
    (
        std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let p = (i * N + j) * 3;
                (o.v[p] != 0).then(|| [f64::from_bits(o.v[p + 1]), f64::from_bits(o.v[p + 2])])
            })
        }),
        lines(&o.report),
    )
}
pub fn readings(record: &str) -> ([Reading; 3], Vec<String>) {
    pairs(admit(record, 0))
}
pub fn vulkan_readings(record: &str) -> ([Reading<3>; 3], Vec<String>) {
    pairs(admit(record, 1))
}
pub fn work(record: &str) -> [[Work; 2]; 3] {
    let o = admit(record, 2);
    std::array::from_fn(|i| std::array::from_fn(|j| unpack(&o.words, &o.reasons, i, j)))
}
pub fn launches(record: &str) -> [[Option<Launch>; 3]; 3] {
    let v = admit(record, 3).v;
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let p = 45 + i * 12 + j * 4;
            (v[p] != 0).then(|| Launch {
                submission: f64::from_bits(v[p + 1]),
                whole: (v[p] == 2).then(|| [f64::from_bits(v[p + 2]), f64::from_bits(v[p + 3])]),
            })
        })
    })
}
pub fn judge(reading: Reading) -> Vec<Finding> {
    judge_by(BARS, reading)
}
pub fn judge_by<const N: usize>(bars: Bars<N>, reading: Reading<N>) -> Vec<Finding> {
    let mut found = Vec::new();
    for start in (0..N).step_by(4096) {
        let end = N.min(start + 4096);
        let v: Vec<_> = (start..end)
            .map(|i| {
                let [a, b] = reading[i].unwrap_or_default();
                [
                    reading[i].is_some() as u64,
                    a.to_bits(),
                    b.to_bits(),
                    bars[i].1.to_bits(),
                ]
            })
            .collect();
        let mut out = vec![0; v.len() * 4];
        let n = gm_judge_batch(v.as_flattened(), &mut out).unwrap() as usize;
        for &[index, status, limit] in &out.as_chunks::<3>().0[..n] {
            let i = start + index as usize;
            let name = bars[i].0;
            found.push(match status {
                1 => Finding::Miss(name, reading[i].unwrap()[0], f64::from_bits(limit)),
                2 => Finding::Unread(name),
                _ => panic!("{}", text(|d| gm_invalid(name.as_bytes(), d))),
            });
        }
    }
    found
}
pub fn medians(pairs: [Option<[f64; 2]>; 3]) -> Option<[f64; 2]> {
    let v = pairs.map(|x| {
        let [a, b] = x.unwrap_or_default();
        [x.is_some() as u64, a.to_bits(), b.to_bits()]
    });
    let mut result = [0; 2];
    gm_medians(v.as_flattened(), &mut result)
        .unwrap()
        .then(|| result.map(f64::from_bits))
}
pub fn findings(record: &str) -> Vec<String> {
    lines(&admit(record, 4).report)
}
pub fn vulkan(record: &str) -> Judged {
    let o = admit(record, 5);
    let a = o.v[100] as usize;
    let b = o.v[101] as usize;
    Judged {
        findings: lines(&o.report[..a]),
        frames: lines(&o.report[a..b]),
        readings: lines(&o.report[b..]),
    }
}
