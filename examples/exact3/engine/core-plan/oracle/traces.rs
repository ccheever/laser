const NONE: u64 = u32::MAX as u64;
type Words = Vec<u64>;

fn words(fields: &[u64]) -> String {
    fields
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
fn packed(r: Range<usize>) -> u64 {
    ((r.start as u64) << 32) | r.end as u64
}
fn number(x: Option<usize>) -> u64 {
    x.map_or(NONE, |i| i as u64)
}
fn anchor_fields(a: &Anchor) -> Words {
    vec![
        number(a.row),
        a.prefix.to_bits(),
        a.within.to_bits(),
        a.follows_end as u64,
        a.beyond.to_bits(),
        a.raw.to_bits(),
    ]
}
fn as_anchor(x: &[u64]) -> Anchor {
    Anchor {
        row: (x[0] != NONE).then_some(x[0] as usize),
        prefix: f64::from_bits(x[1]),
        within: f64::from_bits(x[2]),
        follows_end: x[3] != 0,
        beyond: f64::from_bits(x[4]),
        raw: f64::from_bits(x[5]),
    }
}
fn bits(n: f64) -> u64 {
    n.to_bits()
}

struct Trace {
    label: String,
    idx: SizeIndex,
}
impl Trace {
    fn new(label: &str, estimate: f64) -> Self {
        let v = Self {
            label: label.to_owned(),
            idx: SizeIndex::new(estimate).unwrap(),
        };
        v.record(0, "", &[], &[bits(estimate)], Ok(vec![]));
        v
    }

    fn record(
        &self,
        op: u32,
        keys: impl AsRef<[u8]>,
        ends: &[u64],
        args: &[u64],
        result: Result<Words, IndexError>,
    ) -> Words {
        let code = result.as_ref().err().map_or(0, status);
        self.observed(op, keys, ends, args, code, result.unwrap_or_default())
    }

    fn observed(
        &self,
        op: u32,
        keys: impl AsRef<[u8]>,
        ends: &[u64],
        args: &[u64],
        code: u32,
        answer: Words,
    ) -> Words {
        let data: String = keys.as_ref().iter().map(|v| format!("{v:02x}")).collect();
        println!(
            "trace\t{}\t{op}\t{data}\t{}\t{}\t{code}\t{}",
            self.label,
            words(ends),
            words(args),
            if answer.is_empty() {
                "-".to_owned()
            } else {
                words(&answer)
            }
        );
        answer
    }

    fn replace(&mut self, keys: &[&str], a: Option<&[u64]>) -> Words {
        let mut data = String::new();
        let mut ends = vec![];
        for k in keys {
            data.push_str(k);
            ends.push(data.len() as u64);
        }
        let mut anchor = a.map(as_anchor);
        let before = work::entries();
        let result = self.idx.replace_keys(
            keys.iter().copied().map(Rc::from).collect(),
            anchor.as_mut(),
        );
        let entries = work::entries() - before;
        let mut answer = match result {
            Ok(()) => {
                let mut out = anchor.as_ref().map(anchor_fields).unwrap_or_else(|| vec![NONE]);
                out.resize(10, 0);
                out[9] = entries;
                out
            }
            Err(_) => {
                let mut out = anchor.as_ref().map(anchor_fields).unwrap_or_default();
                out.push(entries);
                out
            }
        };
        let code = result.as_ref().err().map_or(0, status);
        answer = self.observed(4, &data, &ends, a.unwrap_or(&[NONE]), code, answer);
        if code != 0 {
            answer.clear();
        } else if anchor.is_some() {
            answer.truncate(6);
        }
        answer
    }

    fn indexed(&mut self, keys: &[&str], enumeration: &[usize]) {
        let keys: Vec<Rc<str>> = keys.iter().copied().map(Rc::from).collect();
        let mut positions = HashMap::new();
        let mut bytes = String::new();
        let mut pairs = Vec::new();
        for &i in enumeration {
            assert!(positions.insert(keys[i].clone(), i).is_none());
            bytes.push_str(&keys[i]);
            pairs.extend([bytes.len() as u64, i as u64]);
        }
        let before = work::entries();
        let result = self.idx.replace_keys_indexed(keys, positions);
        let entries = work::entries() - before;
        if let Err(ref err) = result {
            self.observed(42, bytes, &pairs, &[], status(err), vec![entries]);
            return;
        }
        self.record(
            42,
            bytes,
            &pairs,
            &[],
            result.map(|_| {
                let mut observed = vec![0; 10];
                observed[9] = entries;
                observed
            }),
        );
    }

    fn splice(&mut self, start: usize, end: usize, middle: &[(&str, Option<usize>)]) {
        let mut keys = String::new();
        let mut moves = vec![];
        let mut entries = vec![];
        for &(key, from) in middle {
            keys.push_str(key);
            moves.extend([keys.len() as u64, number(from)]);
            entries.push((Rc::from(key), from));
        }
        let before = work::entries();
        let result = self.idx.splice_keys(start, end, entries);
        let work = work::entries() - before;
        if let Err(ref err) = result {
            self.observed(9, keys, &moves, &[start as u64, end as u64], status(err), vec![work]);
            return;
        }
        self.record(
            9,
            keys,
            &moves,
            &[start as u64, end as u64],
            result.map(|_| {
                let mut words = vec![0; 10];
                words[0] = start as u64;
                words[1] = end as u64;
                words[9] = work;
                words
            }),
        );
    }

    fn preview(&mut self, edits: &[(usize, f64)]) {
        let mut positions = vec![];
        let mut data = vec![];
        let before = work::entries();
        let mut preview = self.idx.preview_heights();
        for &(i, value) in edits {
            preview.set_height(i, value);
            data.extend_from_slice(&value.to_le_bytes());
            positions.push(i as u64);
        }
        self.record(
            27,
            data,
            &positions,
            &[],
            Ok(vec![
                bits(preview.total_height()),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                work::entries() - before,
            ]),
        );
    }

    fn named_window(&self, raw: f64, viewport: f64, lead: [f64; 2], pins: [Option<&str>; 2]) {
        let [first, second] = pins.map(Option::unwrap_or_default);
        let text = format!("{first}{second}");
        let args = [
            bits(raw), bits(viewport), bits(lead[0]), bits(lead[1]),
            pins[0].is_some() as u64, pins[1].is_some() as u64,
        ];
        let before = work::entries();
        let visits = self.idx.tree.visits.get();
        let result = self.idx.window_led(raw, viewport, lead, pins);
        let reads = work::entries() - before;
        let delta = (self.idx.tree.visits.get() - visits) as u64;
        let width = [first.len() as u64];
        match result {
            Err(e) => { self.observed(51, text, &width, &args, status(&e), vec![reads]); }
            Ok(w) => {
                let [a,b] = pins.map(|k| number(k.and_then(|key| self.idx.position(key))));
                self.record(51, text, &width, &args, Ok(vec![bits(w.offset), packed(w.visible),
                    packed(w.overscan), w.segments.len() as u64, a, b, 0, 0, delta, reads]));
                for (i, segment) in w.segments.into_iter().enumerate() {
                    self.record(34, "", &[], &[i as u64], Ok(vec![packed(segment)]));
                }
            }
        }
    }

    fn step(&mut self, op: u32, key: &str, x: &[u64]) -> Words {
        let idx = &mut self.idx;
        let i = x.first().copied().unwrap_or(0) as usize;
        let f = |i: usize| f64::from_bits(x[i]);
        let before = work::entries();
        let visits = idx.tree.visits.get();
        let mut resolved = 0;
        let res = match op {
            1 => {
                idx.arm();
                Ok(vec![])
            }
            2 => {
                idx.disarm();
                Ok(vec![])
            }
            3 => {
                idx.rollback();
                Ok(vec![])
            }
            5 => idx.push_back(Rc::from(key)).map(|_| vec![]),
            6 => idx.push_front(Rc::from(key)).map(|_| vec![]),
            7 => idx.pop_back().map(|v| vec![v as u64]),
            8 => idx.pop_front().map(|v| vec![v as u64]),
            10 => Ok(vec![idx.len() as u64]),
            11 => Ok(vec![number(idx.position(key))]),
            12 => Ok(match idx.measurement_token_at(i) {
                Some(t) => vec![
                    1,
                    bits(idx.height(i).unwrap()),
                    t.epoch,
                    t.generation,
                    idx.row(i).measured_epoch.unwrap_or(0),
                    idx.key(i).unwrap().len() as u64,
                ],
                None => vec![0],
            }),
            13 => Ok(idx.prefix(i).map_or_else(|| vec![0], |v| vec![1, bits(v)])),
            14 => Ok(vec![
                bits(idx.total_height()),
                bits(idx.leading()),
                bits(idx.trailing()),
                bits(idx.scroll_extent()),
                bits(idx.item_gap()),
                idx.epoch,
                idx.next_generation,
                idx.tree.base as u64,
                idx.tree.head as u64,
            ]),
            15 => Ok(vec![idx.range_measured(i..x[1] as usize) as u64]),
            16 => idx.row_at(f(0)).map(|p| vec![number(p)]),
            17 => Ok(vec![bits(idx.max_offset(f(0)))]),
            18 => Ok(vec![
                idx.noise_at(i, f(1)) as u64,
                bits(idx.denoised(i, f(1))),
            ]),
            19 => Ok(vec![idx.padded_extent_definitely_fits(f(0)) as u64]),
            20 => idx
                .set_measured_height_at(
                    i,
                    MeasurementToken {
                        epoch: x[1],
                        generation: x[2],
                    },
                    f(3),
                )
                .map(|b| vec![b as u64]),
            21 => idx.invalidate_all().map(|_| vec![]),
            22 => idx.invalidate_row(key).map(|t| vec![t.epoch, t.generation]),
            23 => {
                idx.set_leading(f(0));
                Ok(vec![])
            }
            24 => {
                idx.set_trailing(f(0));
                Ok(vec![])
            }
            25 => idx.spread_estimates(i..x[1] as usize, f(2)).map(|_| vec![]),
            26 => {
                let kept: Vec<_> = x[2..].iter().map(|&v| v as usize).collect();
                let result = idx.resize(f(0), f(1), &kept);
                let code = result.as_ref().err().map_or(0, status);
                return self.observed(op, key, &x[2..], &x[..2], code, vec![work::entries() - before]);
            }
            28 => Ok(match idx.measurement_token(key) {
                Some(t) => vec![1, t.epoch, t.generation, idx.is_measured(key) as u64],
                None => vec![0],
            }),
            29 => idx
                .set_measured_height(
                    key,
                    MeasurementToken {
                        epoch: x[1],
                        generation: x[2],
                    },
                    f(3),
                )
                .map(|changed| vec![changed as u64]),
            30 => idx
                .capture_anchor(f(0), f(1), x[2] != 0)
                .map(|a| anchor_fields(&a)),
            31 => {
                let mut a = as_anchor(x);
                idx.retarget_anchor(&mut a, |_| {
                    resolved += 1;
                    (x[6] != NONE).then_some(x[6] as usize)
                });
                Ok(anchor_fields(&a))
            }
            32 => idx
                .restore_anchor(&as_anchor(x), f(6), |_| {
                    resolved += 1;
                    (x[7] != NONE).then_some(x[7] as usize)
                })
                .map(|(a, b)| vec![bits(a), bits(b)]),
            33 => {
                let pins = [x[4], x[5]].map(|p| idx.key(p as usize));
                match idx.window_led(f(0), f(1), [f(2), f(3)], pins) {
                    Ok(w) => {
                        let cost = (idx.tree.visits.get() - visits) as u64;
                        let result = self.record(
                            op,
                            key,
                            &[],
                            x,
                            Ok(vec![
                                bits(w.offset),
                                packed(w.visible),
                                packed(w.overscan),
                                w.segments.len() as u64,
                                x[4],
                                x[5],
                                0,
                                0,
                                cost,
                            ]),
                        );
                        for (i, s) in w.segments.into_iter().enumerate() {
                            self.record(34, "", &[], &[i as u64], Ok(vec![packed(s)]));
                        }
                        return result;
                    }
                    Err(e) => Err(e),
                }
            }
            35 => Ok(vec![bits(idx.tree.sums[i]), idx.tree.measured[i]]),
            50 => Ok(vec![idx.tree.visits.get() as u64,idx.rebuilds as u64]),
            47 => Ok(vec![bits(idx.leading()),bits(idx.trailing()),bits(idx.item_gap())]),
            48 => Ok(vec![idx.shared_key(i).is_some() as u64]),
            49 => {
                let noise = idx.noise_at(i, f(1));
                let before = work::entries();
                let result = idx.denoised(i,f(1));
                return self.observed(op, key, &[], x, 0,
                    vec![noise as u64, bits(result),work::entries()-before]);
            }
            _ => unreachable!(),
        };
        if matches!(op, 16 | 17 | 30..=32) {
            let code = res.as_ref().err().map_or(0, status);
            let answer = res.unwrap_or_default();
            let mut observed = answer.clone();
            if op == 16 && code == 0 {
                observed.resize(8, 0);
                observed.push((idx.tree.visits.get() - visits) as u64);
            }
            if matches!(op, 31 | 32) { observed.push(resolved); }
            observed.push(work::entries() - before);
            self.observed(op, key, &[], x, code, observed);
            return answer;
        }
        if matches!(op, 3 | 5..=8 | 20 | 22 | 25 | 29 | 47 | 48) {
            let code = res.as_ref().err().map_or(0, status);
            let mut answer = res.unwrap_or_default();
            answer.push(work::entries() - before);
            return self.observed(op, key, &[], x, code, answer);
        }
        let res = res.map(|mut answer| {
            if matches!(op, 13 | 15) {
                answer.resize(8, 0);
                answer.push((idx.tree.visits.get() - visits) as u64);
            }
            if matches!(op, 11 | 13 | 15) {
                answer.resize(9, 0);
                if op == 15 {
                    answer[1] = x[1];
                }
                answer.push(work::entries() - before);
            }
            answer
        });
        self.record(op, key, &[], x, res)
    }
    fn do_op(&mut self, op: u32, args: &[u64]) -> Words {
        self.step(op, "", args)
    }
    fn measure(&mut self, i: usize, h: f64) {
        let t = self.idx.measurement_token_at(i).unwrap();
        self.do_op(20, &[i as u64, t.epoch, t.generation, bits(h)]);
    }
    fn copy_committed(&self, key: &str) {
        assert!(self.idx.journal.is_none());
        let before = work::entries();
        let mut copy = self.idx.clone();
        let cost = work::entries() - before;
        let row = copy.position(key);
        let mut generation = 0;
        let mut old = 0;
        if let Some(i) = row {
            let token = copy.measurement_token_at(i).unwrap();
            generation = token.generation;
            assert!(copy.set_measured_height_at(i, token, 17.25).unwrap());
            old = bits(self.idx.height(i).unwrap());
        }
        self.record(
            40,
            key,
            &[],
            &[],
            Ok(vec![
                cost,
                number(row),
                generation,
                old,
                bits(copy.total_height()),
            ]),
        );
    }
    fn copy_armed(&self, key: &str) {
        assert!(self.idx.journal.is_some());
        let before = work::entries();
        let mut copy = self.idx.clone();
        let cost = work::entries() - before;
        let mut out = vec![cost, bits(copy.total_height()), number(copy.position(key))];
        copy.rollback();
        out.extend([
            bits(copy.total_height()),
            number(copy.position(key)),
            copy.len() as u64,
            copy.epoch,
            copy.next_generation,
            bits(self.idx.total_height()),
        ]);
        self.record(41, key, &[], &[], Ok(out));
    }
    fn fingerprint(&self) {
        let idx = &self.idx;
        let before = work::entries();
        let text = idx.fingerprint();
        let charge = work::entries() - before;
        let mut data = vec![idx.len() as u64, idx.next_generation, idx.epoch];
        let sorted: std::collections::BTreeMap<_,_> = idx.positions.iter()
            .map(|(key, pos)| (key, pos.wrapping_sub(idx.ends.origin) as u64)).collect();
        data.extend(sorted.into_values());
        for i in 0..idx.len() {
            let row = idx.row(i);
            data.extend([bits(row.height), row.generation, row.measured_epoch.unwrap_or(0)]);
        }
        data.extend(idx.tree.sums.iter().map(|&v| bits(v)));
        data.extend(idx.tree.measured.iter().copied());
        data.push(charge);
        self.record(53, text, &[], &[], Ok(data));
    }

    fn inspect(&mut self) {
        let mut keys = String::new();
        let mut ends = vec![];
        for k in self.idx.order().iter() {
            keys.push_str(k);
            ends.push(keys.len() as u64);
        }
        self.record(
            36,
            &keys,
            &ends,
            &[],
            Ok(vec![keys.len() as u64, ends.len() as u64]),
        );
        self.do_op(10, &[]);
        self.do_op(14, &[]);
        self.do_op(50, &[]);
        for i in 0..=self.idx.len() + 1 {
            self.do_op(12, &[i as u64]);
            self.do_op(13, &[i as u64]);
        }
        for i in 1..self.idx.tree.base * 2 {
            self.do_op(35, &[i as u64]);
        }
    }
}

fn edge_trace(height: f64, names: &[&str], method: &str) {
    let mut t = Trace::new(
        if method.ends_with("back") {
            "back"
        } else {
            "front"
        },
        height,
    );
    t.replace(&names[..1], None);
    t.do_op(1, &[]);
    t.step(if method.ends_with("back") { 5 } else { 6 }, names[1], &[]);
    t.inspect();
    t.step(11, names[1], &[]);
    t.do_op(3, &[]);
    t.inspect();
    t.step(11, names[0], &[]);
    t.step(11, names[1], &[]);
}

include!("observer.rs");

pub fn traces() {
    // A kept row shorter than the previous gap clamps at the new
    // canonical zero even when the caller supplied a negative zero.
    let mut t = Trace::new("zero_gap", 1.);
    t.replace(&["one"], None);
    t.do_op(26, &[bits(2.), bits(10.)]);
    t.do_op(26, &[bits(3.), bits(-0.), 0]);
    t.inspect();
    // The failed fill uses the same eight leaves as the uncentred
    // order after a push. Refill moves the old head from two to one.
    let mut t = Trace::new("refill", 1.);
    t.replace(&["a", "b", "c", "d"], None);
    t.do_op(26, &[bits(f64::MAX), bits(0.), 0, 1, 2, 3]);
    t.step(5, "tail", &[]);
    assert_eq!(t.idx.tree.head, 2);
    t.do_op(1, &[]);
    t.splice(5, 5, &[("overflow", None)]);
    assert_eq!(t.idx.tree.head, 1);
    t.inspect();
    t.do_op(3, &[]);
    assert_eq!(t.idx.tree.head, 2);
    t.inspect();
    t.splice(5, 5, &[("overflow", None)]);
    t.inspect();
    // Reach the last two generations without 2^64 public operations.
    // The setup frame is consumed by the private replay only.
    for (name, initial) in [("exhausted", u64::MAX), ("last_generation", u64::MAX - 1)] {
        let mut t = Trace::new(name, 3.);
        t.replace(&["a","b","c","d"], None);
        let anchor = t.do_op(30, &[bits(4.), bits(3.), 0]);
        assert_eq!(anchor[0], 1);
        t.idx.next_generation = initial;
        t.record(54, "", &[], &[initial], Ok(vec![]));
        t.do_op(1, &[]);
        // Duplicate validation precedes both anchor changes and row generation.
        t.replace(&["x","y","c","c"], Some(&anchor));
        t.replace(&["a","x","y","c"], Some(&anchor));
        t.indexed(&["d","x","y","c"], &[2,0,3,1]);
        t.splice(1,3,&[("c", Some(2)),("x",None),("y",None)]);
        t.inspect();
        t.do_op(3, &[]);
        t.inspect();
        t.step(5,"a",&[]);
        t.step(6,"x",&[]);
        t.step(22,"c",&[]);
        t.step(22,"missing",&[]);
        t.step(5,"y",&[]);
        t.replace(&["d","c","b","a"],None);
        t.inspect();
    }

    let mut snapshot = Trace::new("fingerprints", 3.25);
    snapshot.fingerprint();
    snapshot.replace(&["aa", "", "a", "雪", "a\0", "a\n", "𐀀"], None);
    snapshot.fingerprint();
    snapshot.measure(2, 0.);
    snapshot.measure(3, 5.75);
    snapshot.do_op(21, &[]);
    snapshot.fingerprint();
    snapshot.step(6, "first", &[]);
    snapshot.step(5, "tail", &[]);
    snapshot.fingerprint();
    snapshot.do_op(1, &[]);
    snapshot.do_op(8, &[]);
    snapshot.fingerprint();
    snapshot.replace(&["a", "aa", "new", "tail"], None);
    snapshot.fingerprint();
    snapshot.do_op(3, &[]);
    snapshot.fingerprint();

    let observer = Trace { label: "observer".into(), idx: SizeIndex::new(1.).unwrap() };
    for (delta, total) in observe_indices() {
        observer.record(52, "", &[], &[delta], Ok(vec![total]));
    }
    let mut mapped = Trace::new("indexed", 2.25);
    mapped.indexed(&["雪", "", "ab", "d"], &[1, 3, 0, 2]);
    mapped.measure(0, 3.75);
    mapped.measure(2, 0.);
    mapped.indexed(&["雪", "", "ab", "d"], &[3, 2, 1, 0]);
    mapped.inspect();
    mapped.step(6, "first", &[]);
    mapped.do_op(1, &[]);
    mapped.indexed(&["d", "first", "ab", "𐀀", "雪"], &[2, 4, 3, 0, 1]);
    mapped.inspect();
    for key in ["", "ab", "first", "雪", "𐀀"] {
        mapped.step(11, key, &[]);
    }
    mapped.do_op(3, &[]);
    mapped.inspect();
    mapped.indexed(&["", "d", "ab"], &[2, 0, 1]);
    mapped.indexed(&[], &[]);
    mapped.indexed(&["雪"], &[0]);
    mapped.step(5, "tail", &[]);
    mapped.indexed(&["tail", "雪", ""], &[1, 0, 2]);
    mapped.replace(&["tail", "", "雪"], None);
    mapped.replace(&["tail", "", "雪"], None);
    mapped.inspect();
    let mut overflow = Trace::new("indexed_overflow", f64::MAX);
    overflow.indexed(&["a"], &[0]);
    overflow.indexed(&["b", "a"], &[1, 0]);
    overflow.inspect();

    let mut c = Trace::new("committed_copy", 1.5);
    c.copy_committed("absent");
    c.replace(&["a", "ø", "", "snow"], None);
    c.measure(1, 3.75);
    c.copy_committed("ø");
    c.step(5, "after", &[]);
    c.step(6, "before", &[]);
    c.copy_committed("before");
    c.copy_committed("after");
    c.do_op(1, &[]);
    c.splice(2, 4, &[("other", None)]);
    c.do_op(2, &[]);
    c.copy_committed("other");
    c.inspect();
    let mut fork = Trace::new("armed_copy", 2.5);
    fork.replace(&["a", "ø", "", "雪"], None);
    fork.do_op(1, &[]);
    fork.copy_armed("a");
    fork.measure(1, 12.);
    fork.measure(1, 11.);
    fork.copy_armed("ø");
    fork.step(5, "after", &[]);
    fork.step(6, "before", &[]);
    fork.copy_armed("before");
    fork.replace(&["b", "d", "ø"], None);
    fork.copy_armed("雪");
    fork.splice(1, 2, &[("other", None)]);
    fork.copy_armed("other");
    fork.do_op(26, &[bits(4.), bits(0.5)]);
    fork.copy_armed("ø");
    fork.do_op(3, &[]);
    fork.inspect();
    fork.do_op(1, &[]);
    fork.measure(3, 4.);
    fork.copy_armed("雪");
    fork.do_op(2, &[]);
    fork.copy_committed("雪");
    // Equal lengths and the same 32-bit FNV-1a hash, 947226146.
    let left = "300f3c06c656";
    let right = "2957ab39b58d";
    let mut keys = Trace::new("hash_collision", 7.);
    keys.replace(&[left, "other", right], None);
    keys.step(11, left, &[]);
    keys.step(11, right, &[]);
    keys.measure(0, 4.);
    keys.measure(2, 12.);
    let a = keys.do_op(30, &[bits(2.), bits(5.), 0]);
    assert_eq!(a[0], 0);
    keys.replace(&["other", right], Some(&a));
    keys.step(11, left, &[]);
    keys.step(11, right, &[]);
    keys.step(6, left, &[]);
    keys.step(5, right, &[]);
    keys.inspect();
    let mut partial = Trace::new("partial_spread", 2.);
    partial.replace(&["a", "b", "c", "d", "e"], None);
    partial.measure(2, 3.);
    partial.do_op(25, &[1, 4, bits(8.)]);
    partial.inspect();
    partial.do_op(25, &[2, 3, bits(2.)]);
    partial.do_op(25, &[4, 20, bits(-2.)]);
    partial.inspect();
    let errors = Trace::new("errors", 0.);
    for err in [
        IndexError::InvalidHeight,
        IndexError::InvalidGeometry,
        IndexError::DuplicateKey("🔑".to_owned()),
        IndexError::UnknownKey("🔑".to_owned()),
        IndexError::DuplicateKey(String::new()),
        IndexError::UnknownKey("雪\0".repeat(22)),
        IndexError::ExtentOverflow,
        IndexError::CapacityOverflow,
        IndexError::GenerationExhausted,
    ] {
        let key = match &err {
            IndexError::DuplicateKey(k) | IndexError::UnknownKey(k) => k.as_str(),
            _ => "🔑",
        };
        let text = err.to_string();
        errors.record(
            37,
            format!("{key}{text}"),
            &[key.len() as u64],
            &[status(&err) as u64],
            Ok(vec![]),
        );
    }
    let mut t = Trace::new("membership", 2.);
    t.inspect();
    t.replace(&["", "🍎", "left", "right", "x"], None);
    t.replace(&["", "🍎", "left", "right", "x"], None);
    t.replace(&["x", "y", "x"], None);
    t.replace(&["", "🍎", "left", "x", "x"], None);
    for op in [7, 8, 1, 1] {
        t.do_op(op, &[]);
    }
    t.step(5, "🍎", &[]);
    t.step(5, "e", &[]);
    t.step(6, "f", &[]);
    t.do_op(7, &[]);
    t.do_op(8, &[]);
    t.step(6, "first", &[]);
    t.step(5, "last", &[]);
    t.step(11, "", &[]);
    t.step(11, "🍎", &[]);
    t.measure(2, 7.);
    t.inspect();
    t.do_op(3, &[]);
    t.inspect();
    t.do_op(1, &[]);
    t.step(6, "new", &[]);
    t.do_op(2, &[]);
    t.do_op(3, &[]);
    t.inspect();
    t.do_op(1, &[]);
    t.replace(&["🍎", "x", "z"], None);
    t.replace(&["z", "y", "q", "w"], None);
    t.do_op(3, &[]);
    t.inspect();
    let mut w = Trace::new("window_pins", 10.);
    w.named_window(0., 4., [1., 2.], [Some(""), None]);
    w.replace(&["", "b", "β", "c", "雪\0", "e", "f"], None);
    w.named_window(14., 6., [1., 2.], [Some("f"), Some("")]);
    for i in [0, 2, 4, 5] {
        w.measure(i, 0.);
    }
    for pins in [
        [None, None], [Some(""), None], [None, Some("")],
        [Some("雪\0"), Some("β")], [Some("β"), Some("β")],
        [Some("missing"), Some("f")], [Some("雪"), Some("unknown")],
    ] {
        for (raw, port, lead) in [
            (-5., 0., [0., 0.]), (10., 8., [1., 6.]), (12., 0., [1., 0.]),
            (40., 4., [18., 2.]), (8., -1., [2., 2.]), (f64::NAN, 4., [4., 4.]),
        ] {
            w.named_window(raw, port, lead, pins);
        }
    }
    for i in [1, 3, 6] {
        w.measure(i, 0.);
    }
    w.named_window(0., 2., [0., 0.], [Some(""), Some("β")]);
    let mut t = Trace::new("anchor_work", 10.);
    t.do_op(16, &[bits(0.)]);
    t.replace(&["a", "b", "c", "d", "e"], None);
    t.measure(1, 0.);
    t.measure(2, 0.);
    t.do_op(23, &[bits(3.)]);
    t.do_op(24, &[bits(6.)]);
    t.do_op(17, &[bits(4.)]);
    for offset in [-1., 0., 10., 29., 30., 34., f64::NAN] {
        t.do_op(16, &[bits(offset)]);
    }
    t.do_op(30, &[bits(f64::INFINITY), bits(4.), 0]);
    t.do_op(30, &[bits(9.), bits(-1.), 0]);
    for (raw, follow) in [(0.,0), (12.,0), (32.,1), (44.,0), (-1.,1)] {
        let a = t.do_op(30, &[bits(raw), bits(4.), follow]);
        for target in [NONE, 3, 0] {
            let mut args = a.clone();
            args.push(target);
            t.do_op(31, &args);
            for port in [-1., f64::NAN, f64::INFINITY, 0., 4.] {
                let mut args = a.clone();
                args.extend([bits(port), target]);
                t.do_op(32, &args);
            }
        }
    }
    let mut t = Trace::new("windows", 10.);
    t.replace(&["a", "b", "c", "d", "e", "f", "g"], None);
    for i in [1, 2, 4, 6] {
        t.measure(i, 0.);
    }
    for (offset, view, before, after, p, q) in [
        (0., 10., 0., 0., 5, 3),
        (0., 30., 30., 30., 6, 0),
        (10., 10., 0., 0., 2, 1),
        (12., 0., 0., 0., 4, 4),
        (-3., 5., 4., 0., NONE, NONE),
        (40., 5., 100., 1., NONE, NONE),
        (f64::NAN, 1., 0., 0., NONE, NONE),
        (0., -1., 0., 0., NONE, NONE),
    ] {
        t.do_op(
            33,
            &[bits(offset), bits(view), bits(before), bits(after), p, q],
        );
    }
    for x in [-1., 0., 9.99, 10., 11., 20., 30., f64::INFINITY] {
        t.do_op(16, &[bits(x)]);
    }
    t.do_op(23, &[bits(3.)]);
    t.do_op(24, &[bits(6.)]);
    t.do_op(17, &[bits(42.)]);
    for (raw, view, follow) in [
        (0., 100., 1),
        (30., 10., 1),
        (26., 10., 1),
        (25., 10., 1),
        (25.01, 10., 1),
        (0., 10., 0),
        (12., 10., 0),
        (50., 10., 0),
    ] {
        let mut a = t.do_op(30, &[bits(raw), bits(view), follow]);
        a.push(bits(view));
        a.push(NONE);
        t.do_op(32, &a);
    }
    let a = t.do_op(30, &[bits(12.), bits(8.), 0]);
    let mut b = a.clone();
    b.push(5);
    t.do_op(31, &b);
    let mut b = t.replace(&["e", "a", "g", "z"], Some(&a));
    b.push(bits(8.));
    b.push(0);
    t.do_op(32, &b);
    t.do_op(23, &[bits(f64::NAN)]);
    t.do_op(24, &[bits(-2.)]);
    t.inspect();
    let mut t = Trace::new("splice", 3.);
    t.replace(&["a", "removed-name", "b", "c", "d"], None);
    t.measure(2, 5.);
    t.do_op(1, &[]);
    t.splice(1, 4, &[("c", Some(3)), ("λ", None), ("b", None)]);
    t.step(11, "λ", &[]);
    t.step(11, "removed-name", &[]);
    t.inspect();
    t.do_op(3, &[]);
    t.inspect();
    t.splice(1, 3, &[("d", None)]);
    t.splice(1, 3, &[("b", Some(2)), ("b", None)]);
    t.splice(1, 3, &[("x", None), ("x", None)]);
    t.splice(1, 2, &[]);
    t.step(11, "d", &[]);
    t.step(11, "b", &[]);
    t.splice(2, 2, &[("z", None)]);
    t.inspect();
    t.splice(0, 5, &[]);
    t.inspect();
    let mut t = Trace::new("refused_splice", f64::MAX);
    t.replace(&["one"], None);
    t.splice(1, 1, &[("two", None)]);
    t.inspect();
    t.measure(0, 1.);
    t.splice(1, 1, &[("two", None)]);
    let a = t.do_op(30, &[bits(0.5), bits(1.), 0]);
    t.replace(&["three", "two"], Some(&a));
    t.replace(&["two", "two"], Some(&a));
    t.do_op(1, &[]);
    t.splice(0, 1, &[("too-large", None)]);
    t.splice(1, 2, &[("two", Some(1)), ("one", None)]);
    t.inspect();
    t.do_op(3, &[]);
    t.inspect();
    t.splice(1, 2, &[("two", Some(1)), ("two", Some(1))]);
    t.splice(1, 2, &[("two", None)]);
    t.inspect();
    let mut t = Trace::new("refused_ends", 4.);
    t.replace(&["a", "b"], None);
    t.step(5, "tail", &[]);
    t.step(6, "head", &[]);
    t.do_op(1, &[]);
    t.splice(1, 2, &[("β", None), ("tail", None)]);
    t.do_op(7, &[]);
    t.do_op(8, &[]);
    t.do_op(3, &[]);
    t.do_op(7, &[]);
    t.do_op(8, &[]);
    t.step(5, "tail", &[]);
    t.step(6, "head", &[]);
    t.do_op(26, &[bits(f64::NAN), bits(0.)]);
    t.do_op(7, &[]);
    t.step(5, "tail", &[]);
    t.do_op(1, &[]);
    t.do_op(26, &[bits(f64::MAX), bits(0.)]);
    t.do_op(7, &[]);
    t.do_op(8, &[]);
    t.do_op(3, &[]);
    t.do_op(7, &[]);
    t.do_op(8, &[]);
    t.inspect();
    let mut t = Trace::new("visit_lifetime", 1.);
    t.replace(&["a","b","c","d"],None);
    t.do_op(13,&[2]);
    t.do_op(1,&[]);
    t.do_op(15,&[1,3]);
    t.measure(1,2.);
    t.do_op(3,&[]);
    t.do_op(50,&[]);
    t.do_op(1,&[]);
    t.do_op(16,&[bits(2.5)]);
    t.do_op(50,&[]);
    t.splice(1,2,&[("z",None)]);
    t.do_op(50,&[]);
    t.do_op(13,&[1]);
    t.do_op(50,&[]);
    t.splice(1,4,&[]);
    t.do_op(50,&[]);
    t.do_op(3,&[]);
    t.do_op(50,&[]);
    t.do_op(1,&[]);
    t.step(5,"tail",&[]);
    t.do_op(50,&[]);
    t.do_op(13,&[1]);
    t.replace(&["a","b"],None);
    t.do_op(50,&[]);
    t.do_op(3,&[]);
    t.do_op(50,&[]);
    t.do_op(1,&[]);
    t.do_op(26,&[bits(2.),bits(0.)]);
    t.do_op(50,&[]);
    t.do_op(13,&[1]);
    t.do_op(2,&[]);
    t.do_op(1,&[]);
    t.do_op(15,&[1,3]);
    t.indexed(&["b","a"],&[1,0]);
    t.do_op(50,&[]);
    t.do_op(3,&[]);
    t.do_op(50,&[]);
    t.inspect();
    let mut t = Trace::new("refused_growth", f64::MAX);
    t.replace(&["one"],None);
    t.do_op(1,&[]);
    t.step(5,"tail",&[]);
    t.inspect();
    t.do_op(19,&[bits(f32::MAX as f64/8.)]);
    t.step(6,"head",&[]);
    t.inspect();
    t.do_op(3,&[]);
    t.inspect();
    t.do_op(19,&[bits(f32::MAX as f64/8.)]);
    t.step(6,"head",&[]);
    t.inspect();
    t.measure(0,0.);
    t.step(5,"tail",&[]);
    t.do_op(1,&[]);
    t.do_op(7,&[]);
    t.step(6,"head",&[]);
    t.do_op(3,&[]);
    t.inspect();
    let mut t = Trace::new("accessors", 5.);
    t.replace(&["one","", "β", "four"],None);
    t.step(5,"tail",&[]);
    t.step(6,"head",&[]);
    t.do_op(23,&[bits(2.)]);
    t.do_op(24,&[bits(1.5)]);
    t.do_op(47,&[]);
    t.measure(1,2.5);
    t.measure(0,0.);
    for i in [0,1,2,5,6] {
        t.do_op(48,&[i]);
        for n in [2.499,0.,0.001,9.] {
            t.do_op(49,&[i,bits(n)]);
        }
    }
    t.do_op(33,&[bits(8.),bits(2.),bits(2.),bits(2.),0,5]);
    t.do_op(26,&[bits(4.),bits(1.),1,2]);
    t.do_op(47,&[]);
    t.do_op(33,&[bits(0.),bits(0.),bits(0.),bits(0.),3,NONE]);
    t.inspect();
    let mut t = Trace::new("spread_work", 4.);
    t.replace(&["one","two","three"],None);
    t.step(5,"tail",&[]);
    t.step(6,"head",&[]);
    t.do_op(1,&[]);
    t.measure(1,4.);
    t.measure(1,4.);
    t.measure(0,3.);
    t.step(22,"head",&[]);
    t.step(22,"two",&[]);
    t.do_op(25,&[0,9,bits(16.)]);
    t.do_op(25,&[1,2,bits(1.)]);
    t.do_op(25,&[0,5,bits(-128.)]);
    t.do_op(25,&[0,5,bits(f64::INFINITY)]);
    t.inspect();
    t.do_op(3,&[]);
    t.inspect();
    let mut t = Trace::new("spread_overflow", 0.);
    t.replace(&["one","two","three"],None);
    t.measure(1,f64::MAX/2.);
    t.do_op(1,&[]);
    t.do_op(25,&[0,3,bits(f64::MAX)]);
    t.inspect();
    t.do_op(3,&[]);
    t.inspect();
    let mut t = Trace::new("parallel_previews", 3.5);
    t.replace(&["a", "b", "c", "d", "e"], None);
    let mut views = [t.idx.preview_heights(), t.idx.preview_heights()];
    for (id, pos, size) in [
        (0, 2, 3.5),
        (1, 2, 0.0),
        (0, 4, 0.125),
        (0, 3, 12.0),
        (1, 0, 1e30),
        (0, 4, 3.5),
        (1, 0, 1e30),
        (1, 0, 5.5),
        (1, 1, f64::MAX),
        (1, 4, f64::MAX),
        (1, 1, 0.0),
        (0, 3, 3.5),
    ] {
        let before = work::entries();
        views[id].set_height(pos, size);
        let a = bits(views[0].total_height());
        let b = bits(views[1].total_height());
        let root = bits(t.idx.tree.total());
        t.record(
            38 + id as u32,
            "",
            &[],
            &[pos as u64, bits(size)],
            Ok(vec![a, b, root, work::entries() - before]),
        );
    }
    let mut t = Trace::new("preview", 2.5);
    t.preview(&[]);
    t.replace(&["a", "b", "c", "d", "e"], None);
    t.preview(&[(2, 2.5)]);
    t.preview(&[(0, 0.), (4, 9.5), (1, 21.), (0, 4.)]);
    t.preview(&[(0, f64::MAX), (2, f64::MAX)]);
    t.inspect();
    t.do_op(1, &[]);
    t.replace(&["x", "y"], None);
    t.preview(&[(1, 1.), (1, 0.)]);
    t.inspect();
    t.do_op(3, &[]);
    t.step(28, "missing", &[]);
    t.step(28, "b", &[]);
    t.step(29, "b", &[0, 1, 2, bits(13.)]);
    t.step(28, "b", &[]);
    t.step(29, "b", &[0, 1, 3, bits(20.)]);
    t.step(29, "missing", &[0, 1, 3, bits(-1.)]);
    t.step(29, "missing", &[0, 1, 3, bits(2.)]);
    t.measure(4, -0.0);
    t.inspect();
    let mut t = Trace::new("measure", 10.);
    t.replace(&["a", "b", "c"], None);
    t.measure(0, 9.);
    t.measure(0, 9.);
    for n in [9., 8.995, 9.005, 9.1, 0.] {
        t.do_op(18, &[0, bits(n)]);
    }
    t.measure(1, 0.);
    t.do_op(18, &[1, bits(0.001)]);
    t.do_op(15, &[0, 2]);
    t.do_op(15, &[0, 3]);
    t.do_op(15, &[2, 2]);
    t.step(22, "lost", &[]);
    t.step(22, "a", &[]);
    t.do_op(20, &[0, 1, 1, bits(10.)]);
    t.do_op(21, &[]);
    t.do_op(20, &[1, 1, 2, bits(10.)]);
    t.do_op(20, &[4, 1, 2, bits(f64::NAN)]);
    t.do_op(20, &[4, 1, 2, bits(1.)]);
    t.measure(1, 22.);
    t.do_op(25, &[0, 4, bits(0.009)]);
    t.do_op(25, &[0, 4, bits(4.)]);
    t.inspect();
    t.do_op(1, &[]);
    t.do_op(26, &[bits(4.), bits(2.), 1]);
    t.inspect();
    t.do_op(3, &[]);
    t.inspect();
    t.do_op(19, &[bits(f64::MAX)]);
    t.do_op(19, &[bits(12.)]);
    t.measure(1, f64::MAX);
    t.measure(2, f64::MAX);
    t.inspect();
    let mut t = Trace::new("overflow", f64::MAX);
    t.replace(&["a", "b"], None);
    t.replace(&["a"], None);
    t.do_op(1, &[]);
    t.step(5, "b", &[]);
    t.do_op(3, &[]);
    t.inspect();
    for seed in 1..=4 {
        let mut rng = seed;
        let mut t = Trace::new(&format!("random_{seed}"), 3.25);
        t.replace(&["a", "b", "c", "d", "e"], None);
        for j in 0..28 {
            rng = u64::wrapping_add(u64::wrapping_mul(rng, 6364136223846793005), 1);
            let i = (rng >> 32) as usize % 5;
            let value = (rng % 59) as f64 / 4.;
            if j % 7 == 0 {
                t.do_op(1, &[]);
            }
            match rng % 6 {
                0 => {
                    t.do_op(16, &[bits(value)]);
                }
                1 => {
                    t.do_op(21, &[]);
                }
                2 => {
                    t.do_op(33, &[bits(value), bits(3.), bits(2.), bits(1.), NONE, NONE]);
                }
                _ => t.measure(i, value),
            }
            t.do_op(13, &[i as u64]);
            if j % 7 == 6 {
                t.do_op(if j % 2 == 0 { 3 } else { 2 }, &[]);
            }
        }
        t.inspect();
    }
}
