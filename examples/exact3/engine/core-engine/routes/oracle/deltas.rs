// Typed fixtures for the part of moved() after the scene properties
// have been read. Slot, generation, navigation key and back are distinct.
use std::collections::{BTreeMap, BTreeSet};
type State = (Option<u64>, bool);
#[derive(Clone, Copy)]
struct Row {
    id: usize,
    now: State,
}
struct Reader(Vec<Row>);
impl Reader {
    fn get(&self, id: usize) -> Option<Row> {
        self.0.get(id).copied()
    }
}
struct Change<'a> {
    created: Vec<usize>,
    updated: &'a [Row],
    removed: Vec<usize>,
    parents: &'a [u64],
}
struct Keyed {
    by_key: BTreeMap<u64, Vec<usize>>,
}
struct Last {
    keyed: Keyed,
}

fn original(
    reader: &Reader,
    change: Change<'_>,
    last: Last,
    prior: &[State],
    numbers: &[u64],
    epoch: u64,
) -> Vec<u64> {
    // CONSTANTS
    let number = |id: usize| numbers[id];
    let held = |id: usize| prior[id];
    let says = |row: &Row| row.now;
    let whole = || vec![epoch];
    // MOVED
}

fn state(x: &mut u64) -> State {
    let v = next(x);
    let key = match v % 5 {
        0 => Some(u64::MAX),
        1 => Some(v % 11),
        2 => Some(v >> 32),
        _ => None,
    };
    (key, v & 1 != 0)
}

fn deltas() -> (u32, u32) {
    let mut x = 1209;
    let mut whole = 0;
    let mut total = 0;
    for i in 0..1_000_000 {
        let epoch = next(&mut x);
        let parents = epoch & 1 != 0;
        let new = (next(&mut x) % 5) as usize;
        let kept = new + (next(&mut x) % 5) as usize;
        let n = kept + (next(&mut x) % 5) as usize;
        let mut reader = Reader(Vec::new());
        let mut prior = Vec::new();
        let mut numbers = Vec::new();
        let mut changes = Vec::new();
        let mut keys = Vec::new();
        let mut last = Last {
            keyed: Keyed {
                by_key: BTreeMap::new(),
            },
        };
        for id in 0..n {
            let old = if id < new {
                (None, false)
            } else {
                state(&mut x)
            };
            let now = if id >= kept {
                (None, false)
            } else if id >= new && next(&mut x) % 3 == 0 {
                old
            } else {
                state(&mut x)
            };
            let number = (next(&mut x) << 32) | id as u64;
            if let Some(key) = old.0 {
                last.keyed.by_key.entry(key).or_default().push(id);
                keys.push(key);
            }
            changes.extend([
                number,
                now.0.is_some() as u64,
                now.0.unwrap_or_default(),
                now.1 as u64,
                old.0.is_some() as u64,
                old.0.unwrap_or_default(),
                old.1 as u64,
                (id >= kept) as u64,
            ]);
            prior.push(old);
            numbers.push(number);
            reader.0.push(Row { id, now });
        }
        let change = Change {
            created: (0..new).collect(),
            updated: &reader.0[new..kept],
            removed: (kept..n).collect(),
            parents: if parents { &[1] } else { &[] },
        };
        keys.sort_unstable();
        let want = original(&reader, change, last, &prior, &numbers, epoch);
        let mut dst = [0; 36];
        let got = k::ce_routes_moved(epoch, &changes, &keys, parents, &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..got],
            want,
            "case {i} epoch {epoch} changes {changes:?} keys {keys:?}"
        );
        whole += u32::from(got == 1);

        // A changed delta must miss before any node is read.
        let mut held = [0; 51];
        let loan = &mut held[..3 + got + n];
        assert!(k::ce_routes_hold(&want, &numbers, loan).unwrap());
        let base = k::ce_routes_read(loan, &want).unwrap() as usize;
        assert_eq!(base, 3 + got);
        numbers.sort_unstable();
        assert_eq!(&loan[base..], numbers);
        if got > 0 {
            dst[got - 1] ^= 1;
            assert_eq!(k::ce_routes_read(loan, &dst[..got]).unwrap(), 0);
        }
        total += 1;
    }
    (total, whole)
}
