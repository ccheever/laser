// Expose the two sorted streams without probing the indexed store again.
impl Looks {
    pub(crate) fn views_difference(&self, other: &Self) -> Option<RowKey> {
        let compare = |phase, a: &[u64], b: &[u64], keys: &[u8], breaks: &[u64]| {
            crate::kv::gc_views_difference(phase, self.serial, other.serial, a, b, keys, breaks)
                .unwrap()
        };
        let mut keys = Vec::new();
        let mut left = self.rows.iter();
        let mut right = other.rows.iter();
        loop {
            let (x, y) = (left.next(), right.next());
            if x.is_none() && y.is_none() {
                break;
            }
            keys.clear();
            let mut a = [0; 10];
            let mut b = [0; 10];
            let n = views_row(x, &mut a, &mut keys);
            let m = views_row(y, &mut b, &mut keys);
            let mut phase = 0;
            loop {
                let (at, step) = match compare(phase, &a[..n], &b[..m], &keys, &[]) {
                    1 => break,
                    2 => return Some(x.unwrap().0.clone()),
                    3 => return Some(y.unwrap().0.clone()),
                    4 => (7, 1),
                    5 => (8, 2),
                    _ => panic!("invalid proof row"),
                };
                (a[at], b[at]) = views_values(
                    views_value(x.unwrap().1, step),
                    views_value(y.unwrap().1, step),
                );
                phase = step;
            }
        }
        for i in 0..self.log.len().max(other.log.len()) {
            keys.clear();
            let mut a = [0; 8];
            let mut b = [0; 8];
            let n = views_log(self.log.get(i), &mut a, &mut keys);
            let m = views_log(other.log.get(i), &mut b, &mut keys);
            match compare(3, &a[..n], &b[..m], &keys, &[]) {
                1 => (),
                2 => return Some(self.log[i].key.clone()),
                3 => return Some(other.log[i].key.clone()),
                _ => panic!("invalid proof log"),
            }
        }
        let breaks: Vec<_> = self
            .breaks
            .iter()
            .chain(&other.breaks)
            .map(|e| (u64::from(e.index) << 32) | u64::from(e.generation))
            .collect();
        match compare(
            4,
            &[self.emptied, self.breaks.len() as u64],
            &[other.emptied, other.breaks.len() as u64],
            &[],
            &breaks,
        ) {
            1 => None,
            2 => Some(self.rows.keys().next().cloned().unwrap_or_else(|| {
                (
                    Owner::Instance {
                        scope: (0, u32::MAX),
                        key: Rc::from([]),
                    },
                    0,
                )
            })),
            _ => panic!("invalid proof metadata"),
        }
    }
}

fn views_key(key: &RowKey, data: &mut [u64], keys: &mut Vec<u8>) {
    let (a, b) = match &key.0 {
        Owner::Entity(e) => (e.index, e.generation),
        Owner::Instance { scope, key } => {
            data[0] = 1;
            data[2] = ((keys.len() as u64) << 32) | u64::from(u32::try_from(key.len()).unwrap());
            keys.extend_from_slice(key);
            *scope
        }
    };
    data[1] = (u64::from(a) << 32) | u64::from(b);
    data[3] = key.1;
}

fn views_row(pair: Option<(&RowKey, &Row)>, data: &mut [u64; 10], keys: &mut Vec<u8>) -> usize {
    let Some((key, row)) = pair else { return 0 };
    views_key(key, data, keys);
    data[4] = row.born;
    data[5] = row.changed;
    data[9] = u64::from(row.before.is_some());
    10
}

fn views_log(event: Option<&Logged>, data: &mut [u64; 8], keys: &mut Vec<u8>) -> usize {
    let Some(e) = event else { return 0 };
    views_key(&e.key, data, keys);
    data[4] = e.serial;
    data[5] = e.change as u64;
    data[6] = e.at.slot as u64;
    data[7] = e.at.born;
    8
}

fn views_value(row: &Row, step: u32) -> &Erased {
    if step == 1 {
        &row.value
    } else {
        row.before.as_ref().unwrap()
    }
}

fn views_values(a: &Erased, b: &Erased) -> (u64, u64) {
    use crate::views_word::Token;
    let scalar = |value: &Erased| {
        (&**value as &dyn Any)
            .downcast_ref::<Buffer<Token>>()
            .and_then(|v| v.0.as_ref())
            .map(|v| u64::from(v.0))
    };
    match (scalar(a), scalar(b)) {
        (Some(x), Some(y)) => (x, y),
        // Only the concrete game can compare two open payloads.
        _ => (0, u64::from(!a.same(&**b))),
    }
}
