// Shared engine and checkpoint fixture. The method bodies below this
// fixture are taken from the pin and from the shipped adapter at build time.
use super::{Commit, Handler, Input, Recorded, entry};
use exact_engine_api::Question;
use exact_session::api::{Op, Range, Refused, Revisions};
struct Turn {
    index: u64,
    url: String,
}
struct Engine(Vec<Turn>, usize);
impl Engine {
    fn turns(&self, at: u64) -> &[Turn] {
        self.0.get(at as usize - self.1..).unwrap_or_default()
    }
}
struct Journal(usize);
impl Journal {
    fn len(&self) -> usize {
        self.0
    }
}
struct State {
    engine: Engine,
    journal: Journal,
    between: Vec<(usize, Between)>,
    revisions: Vec<Revisions>,
    key: (usize, usize, usize),
}
impl State {
    fn located(&self, _: &str) -> Result<(usize, usize, usize), Refused> {
        Ok(self.key)
    }
    fn checkpoint_at(&self, n: usize, c: usize) -> String {
        format!("{n}/{c}")
    }
    fn recorded(&self, i: usize, t: &Turn, c: usize) -> Recorded {
        let mut row = entry(i as u64);
        row.url = t.url.clone();
        row.checkpoint = self.checkpoint_at(i + 1, c);
        row
    }
}
pub fn trace(i: u32, name: &str) -> Vec<Recorded> {
    let len = if (1..=128).contains(&i) {
        512 + i as usize % 3
    } else if i == 0 {
        1
    } else {
        (i as usize / 4) % 9
    };
    let available = if i % 53 == 1 {
        len + 1
    } else {
        len.saturating_sub((i as usize / 36) % 4)
    };
    let n = (i as usize / 144) % (len + 1);
    let calls = if (128..=384).contains(&i) {
        255 + i as usize % 3
    } else {
        (i as usize / 576) % 10
    };
    let mut between = vec![];
    for j in 0..calls {
        let at = j * (len + 1) / calls;
        let op = Op::Sync(Question::SetToken {
            name: name.into(),
            value: String::new(),
        });
        let b = if (j + i as usize) % 3 == 0 {
            Between::ResetPresentation
        } else {
            Between::Call {
                op,
                edit: None,
                source: None,
            }
        };
        between.push((at, b));
    }
    let first = between.partition_point(|(at, _)| *at < n);
    let last = between.partition_point(|(at, _)| *at <= n);
    let cursor = if i & 8 == 0 { first } else { last };
    // A logical journal keeps the real reader's endpoints above 2^32.
    // Since(None) would have to materialize that many records in Rust.
    let offset = if (400..=415).contains(&i) && i % 4 != 2 {
        usize::try_from(1u64 << 32).unwrap_or(0)
    } else {
        0
    };
    let offset = offset * usize::from(n > 0);
    for (at, _) in &mut between {
        *at += offset;
    }
    let state = State {
        engine: Engine(
            (0..available)
                .map(|index| Turn {
                    index: (index + offset) as u64,
                    url: index.to_string(),
                })
                .collect(),
            offset,
        ),
        journal: Journal(len + offset),
        between,
        revisions: vec![],
        key: (n + offset, cursor, 0),
    };
    let range = match i % 4 {
        0 => Range::Last,
        1 => Range::At("id".into()),
        2 => Range::Since(None),
        _ => Range::Since(Some("id".into())),
    };
    state.record(&range).unwrap()
}
