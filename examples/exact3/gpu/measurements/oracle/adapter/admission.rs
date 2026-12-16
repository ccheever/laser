mod k {
    include!(env!("GM_ABI"));
}
use frame_bar::text;
use k::*;

fn rows(record: &str) -> [u64; 102] {
    let mut v = [0; 102];
    let status = gm_readings(record.as_bytes(), &mut v).unwrap();
    if status != 0 {
        let p = v[100] as usize;
        panic!("{}", &record[p..p + v[101] as usize]);
    }
    v
}
fn pair(v: &[u64], p: usize) -> Option<[f64; 2]> {
    (v[p] != 0).then(|| [f64::from_bits(v[p + 1]), f64::from_bits(v[p + 2])])
}
fn lines(s: String) -> Vec<String> {
    s.lines().map(str::to_owned).collect()
}
pub fn readings(record: &str) -> ([Reading; 3], Vec<String>) {
    let v = rows(record);
    (
        std::array::from_fn(|i| std::array::from_fn(|j| pair(&v, i * 15 + j * 3))),
        lines(text(|d| gm_loads(&v, d))),
    )
}
pub fn vulkan_readings(record: &str) -> ([Reading<3>; 3], Vec<String>) {
    let v = rows(record);
    (
        std::array::from_fn(|i| {
            [
                pair(&v, i * 15 + 6),
                pair(&v, 81 + i * 3),
                pair(&v, i * 15 + 12),
            ]
        }),
        lines(text(|d| gm_loads(&v, d))),
    )
}
pub fn work(record: &str) -> [[Work; 2]; 3] {
    let _ = rows(record);
    let mut e = frame_bar::Evidence::default();
    for line in record.lines() {
        e.row(line);
    }
    std::array::from_fn(|i| std::array::from_fn(|j| e.work(i, j)))
}
pub fn launches(record: &str) -> [[Option<Launch>; 3]; 3] {
    let v = rows(record);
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
    bars.into_iter()
        .zip(reading)
        .filter_map(|((name, share), pair)| {
            let [native, control] = pair.unwrap_or_default();
            let f = gm_judge(
                &GmPair {
                    present: pair.is_some() as u32,
                    native,
                    control,
                },
                share,
            )
            .unwrap();
            match f.status {
                0 => None,
                1 => Some(Finding::Miss(name, native, f.limit)),
                2 => Some(Finding::Unread(name)),
                _ => panic!("invalid {name} reading"),
            }
        })
        .collect()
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
    let v = rows(record);
    lines(text(|d| gm_report(&v, 0, &[0; 36], &[], d)))
}
pub fn vulkan(record: &str) -> Judged {
    let v = rows(record);
    let mut words = [0; 36];
    let mut bytes = vec![0; 2048];
    while gm_evidence(record.as_bytes(), &mut words, &mut bytes).unwrap() == u32::MAX {
        bytes.resize(bytes.len() * 2, 0)
    }
    let output = |mode| lines(text(|d| gm_report(&v, mode, &words, &bytes, d)));
    Judged {
        findings: output(1),
        frames: output(3),
        readings: output(2),
    }
}
