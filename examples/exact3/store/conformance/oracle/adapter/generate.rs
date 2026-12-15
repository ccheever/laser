use exact_store_api::{Bound, Durability, Operation, Range};

pub(crate) enum Step<'a> {
    Commit(Vec<Operation>, Durability),
    Get(&'a [u8]),
    Many(Vec<&'a [u8]>),
    Range(Range<'a>, usize),
    Space,
    Maintain,
    Takeover(Vec<Operation>),
}
pub(crate) struct Generator {
    keys: Vec<u8>,
    state: [u64; 1],
    buf: Vec<u8>,
}

fn word(bytes: &mut &[u8]) -> u32 {
    let (a, b) = bytes.split_at(4);
    *bytes = b;
    u32::from_le_bytes(a.try_into().unwrap())
}
fn take<'a>(bytes: &mut &'a [u8], n: u32) -> &'a [u8] {
    let (a, b) = bytes.split_at(n as usize);
    *bytes = b;
    a
}
fn key<'a>(bytes: &mut &'a [u8]) -> &'a [u8] {
    let n = word(bytes);
    take(bytes, n)
}
impl Generator {
    pub(crate) fn new(seed: u64) -> Self {
        let mut g = Self {
            keys: vec![0; 4096],
            state: [0],
            buf: vec![0; 112000],
        };
        assert!(sc_k::sc_init(seed, &mut g.keys, &mut g.state).unwrap());
        g
    }
    pub(crate) fn next(&mut self, step: usize) -> Step<'_> {
        let n = sc_k::sc_next(
            &self.keys,
            &mut self.state,
            step as u64,
            usize::BITS / 8,
            &mut self.buf,
        )
        .unwrap();
        let (h, mut bytes) = self.buf[..n as usize].split_at(7);
        match h[0] {
            1 | 7 => {
                let mut ops = vec![];
                while !bytes.is_empty() {
                    let k = key(&mut bytes).to_vec();
                    let n = word(&mut bytes);
                    ops.push(if n == u32::MAX {
                        Operation::Delete(k)
                    } else {
                        Operation::Put(k, take(&mut bytes, n).to_vec())
                    });
                }
                if h[0] == 7 {
                    Step::Takeover(ops)
                } else {
                    Step::Commit(
                        ops,
                        if h[1] == 0 {
                            Durability::Strict
                        } else {
                            Durability::Relaxed
                        },
                    )
                }
            }
            2 => Step::Get(key(&mut bytes)),
            3 => {
                let mut keys = vec![];
                while !bytes.is_empty() {
                    keys.push(key(&mut bytes));
                }
                Step::Many(keys)
            }
            4 => {
                let mut bound = |tag| match tag {
                    0 => Bound::Unbounded,
                    1 => Bound::Included(key(&mut bytes)),
                    2 => Bound::Excluded(key(&mut bytes)),
                    _ => unreachable!(),
                };
                Step::Range(
                    Range {
                        lo: bound(h[2]),
                        hi: bound(h[3]),
                        limit: h[4] as usize,
                        reverse: h[5] != 0,
                    },
                    if h[6] == 0 { usize::MAX } else { h[6] as usize },
                )
            }
            5 => Step::Space,
            6 => Step::Maintain,
            _ => unreachable!(),
        }
    }
}
