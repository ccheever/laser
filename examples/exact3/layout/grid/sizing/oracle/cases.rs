// Replay Rust answers exported from selected sweep cases (oracle/cases.tsv)
// against the K owner. Each case is a list of operations in the words the
// adapter exchanges with the session; see export in oracle/sweep.rs.
include!("sizing.rs");

struct Ops<'a>(std::slice::Iter<'a, i64>);
impl Ops<'_> {
    fn next(&mut self) -> i64 {
        *self.0.next().expect("truncated case")
    }
    fn words<const N: usize>(&mut self) -> [u64; N] {
        std::array::from_fn(|_| self.next() as u64)
    }
}

fn replay(case: &str, v: &[i64]) {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.check_products(0, false).unwrap());
    let mut ops = Ops(v.iter());
    let mut items = 0;
    loop {
        let op = ops.next();
        match op {
            0 => {
                let first = ops.next();
                let end = ops.next();
                let gap = ops.next() as i32;
                let definite = ops.next() != 0;
                let basis = ops.next() as i32;
                let lower = ops.next() as i32;
                let upper = ops.next() as i32;
                let min = ops.next() != 0;
                let align = ops.next() as u32;
                assert!(s.init(0, first, end, gap, definite, basis, lower, upper, min, align).unwrap(), "{case}");
                let ratio = ops.next() as u8;
                let fit = ops.next() as u8;
                let (a, b) = (ops.next(), ops.next());
                assert!(s.options(0, ratio, 0, fit, a, b).unwrap(), "{case}");
                items = ops.next() as u64;
            }
            1 => {
                let mut line = [0];
                let requested = s.request_line(0, &mut line).unwrap();
                let mut data = [0; 14];
                let (mut covered, mut value, mut cyclic, mut refused) = (1, 0, false, false);
                if ops.next() != 0 {
                    assert!(requested && line[0] == ops.next(), "{case}: line request");
                    data = ops.words();
                    covered = ops.next() as u32;
                    value = ops.next();
                    cyclic = ops.next() != 0;
                    refused = ops.next() != 0;
                } else {
                    assert!(!requested, "{case}: unexpected line request");
                }
                let mut r = [0; 6];
                assert!(s.step(0, items, &data, covered, value, cyclic, refused, &mut r).unwrap(), "{case}");
                let expected = [ops.next(), ops.next(), ops.next(), ops.next()];
                let actual = [r[0] as i64, r[1] as i64, r[2] as i32 as i64, r[3] as i64];
                assert_eq!(actual, expected, "{case}: step");
            }
            2 => {
                let (a, b) = (ops.next() as u64, ops.next() as u64);
                let need = ops.next();
                let intrinsic = ops.next();
                let k_need = s.need(0, a, b).unwrap();
                let k_intrinsic = s.intrinsic(0, a, b).unwrap();
                if need < 0 {
                    assert_eq!((k_need, k_intrinsic), (u32::MAX, u32::MAX), "{case}: span refusal");
                } else {
                    assert_eq!((i64::from(k_need), i64::from(k_intrinsic)), (need, intrinsic), "{case}: probe");
                }
            }
            3 => {
                let (a, b) = (ops.next() as u64, ops.next() as u64);
                let data: [u64; 13] = ops.words();
                assert!(s.contribute(0, a, b, &data).unwrap(), "{case}: contribute");
            }
            4 => assert_eq!(s.another(0).unwrap(), ops.next() != 0, "{case}: another"),
            5 => {
                let mut dst = [0; 2];
                let present = s.edges(0, &mut dst).unwrap();
                let expected = (ops.next() != 0, ops.next(), ops.next());
                assert_eq!(expected.0, present, "{case}: edges");
                if present {
                    assert_eq!((dst[0] as i64, dst[1] as i64), (expected.1, expected.2), "{case}: edges");
                }
            }
            6 => {
                let (a, b) = (ops.next() as u64, ops.next() as u64);
                let mut dst = [0; 2];
                assert!(s.area(0, a, b, &mut dst).unwrap(), "{case}: area");
                let expected = (ops.next(), ops.next());
                assert_eq!((dst[0] as i64, dst[1] as i32 as i64), expected, "{case}: area {a}..{b}");
            }
            7 => {
                let line = ops.next();
                let start = ops.next() != 0;
                let some = ops.next() != 0;
                let value = ops.next();
                let k = s.edge(0, line, start, false).unwrap();
                match i32::try_from(k) {
                    Ok(x) => assert!(some && i64::from(x) == value, "{case}: edge {line} {start}: {k}"),
                    Err(_) => assert!(!some, "{case}: edge {line} {start}: {k}"),
                }
            }
            8 => break,
            9 => assert!(s.append(0, &ops.words::<14>()).unwrap(), "{case}: append"),
            10 => {
                let gap = ops.next() as i32;
                let definite = ops.next() != 0;
                let basis = ops.next() as i32;
                let lower = ops.next() as i32;
                let upper = ops.next() as i32;
                let align = ops.next() as u32;
                let inner = s.finish(0, gap, definite, basis, lower, upper, align).unwrap();
                assert_eq!(inner, ops.next(), "{case}: finish");
            }
            11 => {
                let index = ops.next() as u64;
                let mut dst = [0; 3];
                assert!(s.read(0, index, &mut dst).unwrap(), "{case}: read");
                let expected = [ops.next(), ops.next(), ops.next()];
                assert_eq!([dst[0] as i32 as i64, dst[1] as i64, dst[2] as i64], expected, "{case}: read {index}");
            }
            _ => panic!("{case}: unknown operation {op}"),
        }
    }
    assert!(ops.0.next().is_none(), "{case}: trailing words");
    s.destroy(0).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let mut count = 0;
    for line in text.lines() {
        let (case, words) = line.split_once('\t').unwrap();
        let v: Vec<i64> = words.split(' ').map(|w| w.parse().unwrap()).collect();
        replay(case, &v);
        count += 1;
    }
    println!("{count}");
}
