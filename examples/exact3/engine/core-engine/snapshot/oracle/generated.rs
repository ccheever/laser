#![allow(dead_code, unused_imports)]
// Private Rust readers are copied unmodified by harvest, with public
// entry points appended in scratch. The other side is the release K ABI.
mod helpers;
mod index;
use exact_plan::{builder::PlanBuilder, Code, Plan, TypeKind, Value};
use exact_plan_analysis::viewport::{Posture, Preferences, Viewport};
use serde_json::json;
use std::time::Instant;
include!("viewport.rs");
include!("packed.rs");
mod key {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_helpers.rs"));
}
mod vp {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_viewport.rs"));
}
mod code {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_code.rs"));
}
mod child {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_index.rs"));
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick<'a>(&mut self, values: &'a [&'a str]) -> &'a str {
        values[self.next() as usize % values.len()]
    }
    fn damage(&mut self, b: &mut Vec<u8>, tag: u8) {
        let i = (self.next() as usize) % (b.len() + 1);
        match self.next() % 9 {
            0 => b.truncate(i),
            1 => b.insert(i, tag),
            2 if i < b.len() => b[i] = tag,
            _ => (),
        }
    }
    fn address(&mut self, i: u32) -> Vec<u8> {
        use std::fmt::Write;
        let mut s = String::new();
        for _ in 0..1 + self.next() % 5 {
            let n = self.next();
            if n % 7 == 0 {
                write!(s, "/{n}").unwrap();
                continue;
            }
            let mut text = match n % 10 {
                0 => format!("u{n}"),
                1 => n.to_string(),
                2 => format!(
                    "n:-{n}.{}e{}",
                    self.next(),
                    (self.next() % 701) as i32 - 350
                ),
                3 => format!(
                    "n:{}",
                    self.pick(&[
                        "-0",
                        "+0",
                        "NaN",
                        "inf",
                        "+infinity",
                        "0x1",
                        "1e400",
                        "5e-324",
                        "1_2",
                        ".",
                        "1.7976931348623157e308"
                    ])
                ),
                4 => format!("b:{}", self.pick(&["true", "false", "", ":"])),
                5 => self
                    .pick(&["", "u", "d:", "d00:", "雪", "😀", "é", "::/"])
                    .to_owned(),
                _ => format!(
                    "s:{}{}{}",
                    self.pick(&["雪", "😀", "\0", "\n\r", "\t", "\\", "\"", "é"]),
                    char::from(n as u8),
                    n
                ),
            };
            if self.next() % 4 == 0 {
                text = format!("d{n}:{text}")
            }
            if i % 65537 == 0 {
                text.push_str(&"長".repeat(1024))
            }
            let size = text.len();
            let length = match self.next() % 18 {
                0 => format!("{:03}", size),
                1 => format!("+{size}"),
                2 => (size + 1).to_string(),
                3 => size.saturating_sub(1).to_string(),
                4 => self
                    .pick(&["", "-1", "18446744073709551615", "18446744073709551616"])
                    .into(),
                _ => size.to_string(),
            };
            write!(s, ":{length}:{text}").unwrap();
        }
        let mut b = s.into_bytes();
        if i % 17 == 0 {
            self.damage(&mut b, i as u8)
        }
        b
    }
    fn program(&mut self, i: u32) -> Vec<u8> {
        let mut body = Vec::new();
        for _ in 0..1 + self.next() % 5 {
            let v = self.next();
            let op = match self.next() % 8 {
                0 => i as u8,
                1 => 33,
                2 => 7,
                3 => 4,
                _ => (v % 61) as u8,
            };
            body.push(op);
            let width = match op {
                0 => 8,
                1 | 33 => 1,
                9..=12 | 38 | 47 => 2,
                35 => 6,
                41 => 10,
                2 | 6..=8 | 13 | 14 | 29..=31 | 34 | 42..=46 | 48..=60 => 4,
                _ => 0,
            };
            for _ in 0..width {
                body.push(self.next() as u8)
            }
            if op == 7 && v % 2 == 0 {
                let len = body.len();
                body[len - 4..].fill(0)
            }
            if op == 33 {
                *body.last_mut().unwrap() = i as u8
            }
        }
        if i % 3 != 0 {
            let mut bytes = vec![7, 0, 0, 0, 0, 49, 0, 0, 0, 0];
            let field = [38, 0, 0, 12, i as u8, (i >> 8) as u8];
            if i & 1 == 0 {
                bytes.extend(field)
            }
            bytes.extend(body);
            if i & 1 != 0 {
                bytes.extend(field)
            }
            bytes.push(21);
            if i & 2 != 0 {
                bytes.push(40)
            }
            let target = bytes.len() as u32;
            bytes[6..10].copy_from_slice(&target.to_le_bytes());
            bytes.extend([33, 24]);
            if i & 4 != 0 {
                bytes.push(40)
            }
            body = bytes;
        }
        self.damage(&mut body, i as u8);
        body
    }
}

fn keys(bytes: &[u8], i: u32) -> bool {
    let answer = std::str::from_utf8(bytes)
        .ok()
        .and_then(helpers::parse_for_oracle);
    let mut text = vec![0; bytes.len()];
    let mut ends = vec![0; bytes.len() / 3];
    for outer in [false, true] {
        let present = i % 13 != 0;
        let utf8 = i % 11 != 0;
        let n = loop {
            let n = if outer {
                key::ce_snapshot_row_keys_for(present, utf8, bytes, &mut text, &mut ends)
            } else {
                key::ce_snapshot_parse_core_row_keys(bytes, &mut text, &mut ends)
            }
            .unwrap();
            if n != -1 {
                break n;
            }
            assert!(text.len() < 1 << 20, "capacity {bytes:?}");
            text.resize((2 * text.len()).max(8), 0);
        };
        let expected = if outer && (!present || !utf8) {
            Some(&[][..])
        } else if outer {
            Some(answer.as_deref().unwrap_or_default())
        } else {
            answer.as_deref()
        };
        assert_eq!(
            n,
            expected.map_or(-2, |v| v.len() as i64),
            "key {i} {bytes:?}"
        );
        let mut start = 0;
        for (s, &end) in expected.unwrap_or_default().iter().zip(&ends) {
            assert_eq!(
                &text[start..end as usize],
                s.as_bytes(),
                "key {i} {bytes:?}"
            );
            start = end as usize;
        }
        text.fill(0);
        ends.fill(0);
    }
    answer.is_some()
}

fn same(bytes: &[u8], steps: &[exact_core_eval::Step], words: &[u64]) {
    let expected = packed_steps(bytes, steps);
    for (j, pair) in expected.chunks_exact(2).enumerate() {
        assert_eq!(
            words[j],
            pair[0] as u64 | ((pair[1] as u64) << 32),
            "step {j} {bytes:?}"
        );
    }
}

fn program(p: &mut Plan, raw: &[u8], i: u32) -> (bool, bool) {
    let len = raw.len() as u32;
    let slice = Code { offset: 0, len };
    p.code = raw.to_vec().into();
    p.derives[0].body = slice;
    let mut words = [0; 256];
    let mut message = [0; 128];
    let status = code::ce_snapshot_uncached(raw, &mut words, &mut message).unwrap();
    let expected = exact_core_eval::lower(raw);
    match &expected {
        Ok(steps) => {
            assert_eq!(status, steps.len() as i64, "lower {raw:?}");
            same(raw, steps, &words)
        }
        Err(e) => {
            assert_eq!(status, -(e.len() as i64), "lower {raw:?} {e}");
            assert_eq!(&message[..e.len()], e.as_bytes(), "lower {raw:?}")
        }
    }
    let mut flags = [0];
    assert_eq!(
        code::ce_snapshot_constants(&[0, 0, len], raw, &mut flags).unwrap(),
        0,
        "const {raw:?}"
    );
    assert_eq!(
        flags[0] != 0,
        index::constant_for_oracle(p),
        "const {raw:?}"
    );
    let enabled = i % 7 != 0;
    let find = index::detect_for_oracle(p, slice, &[enabled]);
    let mut row = [0; 7];
    let mut key = [0; 256];
    let found =
        code::ce_snapshot_detect_pk_find(raw, &[enabled as u32], &mut row[2..], &mut key).unwrap();
    assert_eq!(found, if find.is_some() { 0 } else { 5 }, "find {raw:?}");
    if let Some(f) = &find {
        assert_eq!(
            (row[2], row[3], row[6]),
            (f.list_derive_id, f.field_idx, f.key_steps.len() as u32),
            "find {raw:?}"
        );
        let start = if raw[10..14] == [38, 0, 0, 12] {
            16
        } else {
            10
        };
        let end = start + f.key_steps.last().unwrap().pc;
        assert_eq!(
            (row[4], row[5]),
            (start as u32, end as u32),
            "key span {raw:?}"
        );
        let mut b = raw[start..end].to_vec();
        b.push(40);
        same(&b, &f.key_steps, &key);
    }
    let mut dir = [0; 6];
    let mut cursor = [0; 2];
    let id = u32::from(len > 0 && expected.is_ok());
    words.fill(0);
    assert_eq!(
        code::ce_snapshot_steps(raw, 0, len, &mut dir, &mut words, &mut cursor).unwrap(),
        id as i64,
        "cache {raw:?}"
    );
    if let Ok(steps) = &expected {
        same(raw, steps, &words);
        assert_eq!(cursor, [id, steps.len() as u32])
    }
    let mut out = [0; 7];
    let mut again = [0; 256];
    let tag = i % 6;
    assert_eq!(
        code::ce_snapshot_index_program(
            raw,
            &[enabled as u32],
            tag,
            0,
            len,
            &mut dir,
            &mut words,
            &mut cursor,
            &mut out,
            &mut again
        )
        .unwrap(),
        0,
        "program {raw:?}"
    );
    assert_eq!(&out[..2], &[id, (tag == 0) as u32]);
    if tag % 2 == 0 && find.is_some() {
        assert_eq!(out[2..], row[2..]);
        assert_eq!(again, key)
    } else {
        assert_eq!(out[6], 0)
    }
    (expected.is_ok(), find.is_some())
}

fn resource(r: &mut Random, i: u32, p: &Plan, ty: exact_plan::TypesId) -> bool {
    let mut v = Viewport::sized(r.next() as f64 / 7., r.next() as f64 / 61.);
    v.preferences = Preferences::from_bits(r.next());
    v.fold.posture = Posture::from_bits(i & 1);
    v.fold.cols = 1 + r.next() % 8;
    v.fold.rows = 1 + r.next() % 4;
    v.keyboard_height = r.next() as f64 / 17.;
    v.device_pixel_ratio = (i % 3 != 0).then_some(1. + (r.next() % 5) as f64 / 2.);
    let (kind, names, kinds) = fields_for(p, ty);
    let wire = viewport_bytes(v);
    let view = helpers::viewport_record(p, ty, v)
        .map(|v| v.to_bytes())
        .unwrap_or_default();
    let mut dst = [0; 2048];
    let n = vp::ce_snapshot_viewport_record(kind, &names, &kinds, &wire, &mut dst).unwrap();
    assert_eq!(n, view.len() as i64, "viewport {names:?} {wire:?}");
    assert_eq!(
        &dst[..n as usize],
        view.as_slice(),
        "viewport {names:?} {wire:?}"
    );

    let mut value = match i % 10 {
        0 => Value::Bool(i & 16 != 0),
        1 => Value::Number(f64::from_bits((r.next() as u64) << 32 | r.next() as u64)),
        2 => Value::str(&format!("\n雪\0😀{i}")),
        3 => Value::list(vec![Value::Unit, Value::NONE]),
        4 => Value::record(vec![Value::some(Value::Bool(true)), Value::str("a")]),
        _ => Value::Unit,
    }
    .to_bytes();
    if i % 10 == 5 {
        value = vec![i as u8, 0, 0, 0, 0]
    }
    if i % 10 == 6 {
        value = vec![2, 1, 0, 0, 0, i as u8]
    }
    if i % 10 == 7 {
        value = vec![1, i as u8]
    }
    if i % 10 == 8 {
        value = vec![((i / 10) % 256) as u8]
    }
    if i % 10 == 9 {
        value.splice(0..0, std::iter::repeat_n(5, (i / 10 % 72) as usize));
    }
    r.damage(&mut value, (i >> 4) as u8);
    let expected = Value::from_bytes(&value)
        .ok()
        .map(|x| x.to_bytes())
        .unwrap_or_default();
    let source = if i % 11 == 0 {
        "exactViewport"
    } else {
        r.pick(&["", "test", "exactViewpor", "exactViewport\0"])
    };
    let is_view = source == exact_plan_analysis::viewport::SOURCE;
    assert_eq!(
        vp::ce_snapshot_viewport_source(source.as_bytes()).unwrap(),
        is_view
    );
    let use_default = i % 3 == 1;
    let (a, b) = if use_default {
        (&[][..], value.as_slice())
    } else {
        (value.as_slice(), &[][..])
    };
    dst.fill(0);
    let result = vp::ce_snapshot_resource_value(
        &[],
        ty.0,
        kind,
        source.as_bytes(),
        &names,
        &kinds,
        &wire,
        a,
        b,
        !use_default || value.is_empty(),
        &mut dst,
        &mut [0; 128],
    )
    .unwrap();
    let selected = if is_view && !view.is_empty() {
        &view
    } else {
        &expected
    };
    let slot = if is_view && !view.is_empty() {
        0
    } else if use_default && !value.is_empty() {
        3
    } else if expected.is_empty() {
        0
    } else {
        1
    };
    assert_eq!(
        result,
        (slot << 32) | selected.len() as u64,
        "value {value:?} source {source:?} {i}"
    );
    assert_eq!(
        &dst[..selected.len()],
        selected.as_slice(),
        "value {value:?} {i}"
    );
    !expected.is_empty()
}

// Keep the immutable Rust and K list indexes for the same eight probes.
// A second field disambiguates duplicate keys without comparing addresses.
fn lookup_cases(seed: u64) -> serde_json::Value {
    let mut r = Random(seed);
    let plan = std::sync::Arc::new(PlanBuilder::new(0, 0).plan().clone());
    let mut idx = index::PlanIndex::new(plan.clone());
    let (mut checked, mut last, mut misses, mut rejected) = (0, 0, 0, 0);
    for case in 0..125_000u32 {
        let id = case % 256;
        if id == 0 {
            idx = index::PlanIndex::new(plan.clone());
        }
        let n = (r.next() % 16) as usize;
        let mut keys: Vec<_> = (0..n).map(|_| 1 + r.next() % 23).collect();
        if n > 0 && case % 13 == 0 {
            keys[n - 1] = 0;
        }
        let rows: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(i, &key)| {
                let name = if key == 0 {
                    Value::Unit
                } else {
                    Value::str(&key.to_string())
                };
                Value::record(vec![name, Value::Number(i as f64)])
            })
            .collect();
        let list = Value::list(rows.clone());
        let mut table = vec![0; n + 1];
        let status = code::ce_snapshot_pk_index(true, &keys, &mut table).unwrap();
        for probe in 0..8 {
            let key = match probe {
                0 => keys.last().copied().unwrap_or(1),
                1 => keys.first().copied().unwrap_or(1),
                2 => u32::MAX,
                _ => 1 + r.next() % 23,
            };
            let want = idx.try_pk_lookup(id, 0, &list, &key.to_string());
            let got = match status {
                5 => {
                    rejected += 1;
                    None
                }
                0 => {
                    let hit = code::ce_snapshot_try_pk_lookup(&keys, &table, key).unwrap() as usize;
                    Some(if hit == 0 {
                        misses += 1;
                        Value::NONE
                    } else {
                        last += u32::from(hit == n);
                        Value::some(rows[hit - 1].clone())
                    })
                }
                _ => panic!("pk_index {keys:?} status {status}"),
            };
            assert_eq!(got, want, "lookup {case}: {keys:?} key={key}");
            checked += 1;
        }
    }
    assert!(last > 0 && misses > 0 && rejected > 0);
    json!({"cases":checked, "last":last, "miss":misses, "disabled":rejected})
}

fn tied_roots(seed: u64) -> usize {
    let mut r = Random(seed);
    let mut checked = 0;
    for n in [16, 17, 18, 40]
        .into_iter()
        .chain((0..200).map(|i| 18 + i * 2))
    {
        let mut b = PlanBuilder::new(0, 0);
        let mut rows = Vec::new();
        for id in 0..n {
            let order = match n {
                18 => (n - id) / 3,
                40 => id % 2,
                _ => r.next() % 4,
            };
            b.node(0, None, None, order, &[], &[], None);
            rows.extend([0, id, 0, 0, order, 0]);
        }
        let stock = index::PlanIndex::new(std::sync::Arc::new(b.plan().clone()));
        let wanted: Vec<_> = stock
            .children(None, None)
            .iter()
            .map(|child| match child {
                index::ChildItem::Node(id) => id.0,
                _ => unreachable!(),
            })
            .collect();
        let mut ids = vec![0; n as usize];
        let mut offsets = vec![0; ids.len() + 2];
        let mut each = vec![0; ids.len()];
        assert_eq!(
            child::ce_plan_index_new(&rows, n, 0, &mut offsets, &mut each, &mut ids).unwrap(),
            0
        );
        assert_eq!(ids, wanted, "ties {rows:?}");
        checked += 1;
    }
    checked
}

// A malformed unowned derive is outside the admitted plan domain.
// PlanIndex::new panics before publication. K reports status 2 and
// the adapter checks the status before it can construct the index.
fn malformed_derive() -> u32 {
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    b.derive("bad", ty, Code { offset: 0, len: 1 });
    let mut plan = b.plan().clone();
    plan.code = vec![].into();
    let status = code::ce_snapshot_constants(&[0, 0, 1], &plan.code, &mut [0]).unwrap();
    assert_eq!(status, 2);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        index::PlanIndex::new(std::sync::Arc::new(plan))
    }));
    std::panic::set_hook(hook);
    assert!(result.is_err());
    status
}

fn stress() -> serde_json::Value {
    let n = 200000;
    let rows: Vec<_> = (0..n).flat_map(|id| [0, id, 0, 0, n - id, 0]).collect();
    let mut ids = vec![0; n as usize];
    let mut offsets = vec![0; n as usize + 2];
    let mut each = vec![0; n as usize];
    let start = Instant::now();
    assert_eq!(
        child::ce_plan_index_new(&rows, n, 0, &mut offsets, &mut each, &mut ids).unwrap(),
        0
    );
    let sort = start.elapsed().as_micros();
    assert!(ids.into_iter().eq((0..n).rev()));
    let count = 20000;
    let mut data = vec![];
    let mut meta = vec![];
    for id in 0..count {
        meta.extend([0, data.len() as u32, if id + 1 == count { 1 } else { 5 }]);
        if id + 1 == count {
            data.push(4)
        } else {
            data.push(7);
            data.extend((id + 1u32).to_le_bytes())
        }
    }
    let mut flags = vec![0; count as usize];
    let start = Instant::now();
    assert_eq!(
        code::ce_snapshot_constants(&meta, &data, &mut flags).unwrap(),
        0
    );
    let chain = start.elapsed().as_micros();
    assert!(flags.iter().all(|&v| v == 1));
    *data.last_mut().unwrap() = 7;
    data.extend(0u32.to_le_bytes());
    *meta.last_mut().unwrap() = 5;
    assert_eq!(
        code::ce_snapshot_constants(&meta, &data, &mut flags).unwrap(),
        0
    );
    assert!(flags.iter().all(|&v| v == 0));
    let m = 50000;
    let raw = vec![4; m];
    let mut dir = vec![0; 6 * m];
    let mut words = vec![0; 2 * m];
    let mut cursor = [0, 0];
    let start = Instant::now();
    for pos in 0..m as u32 {
        assert_eq!(
            code::ce_snapshot_steps(&raw, pos, 1, &mut dir, &mut words, &mut cursor).unwrap(),
            pos as i64 + 1
        )
    }
    let cache = start.elapsed().as_micros();
    for pos in (0..m as u32).rev() {
        assert_eq!(
            code::ce_snapshot_steps(&raw, pos, 1, &mut dir, &mut words, &mut cursor).unwrap(),
            pos as i64 + 1
        )
    }
    assert_eq!(cursor, [m as u32, m as u32]);
    json!({"sort_us":sort,"roots":n,"chain_us":chain,"derives":count,"cache_us":cache,"programs":m})
}

fn main() {
    let seed = 0xcafe1935;
    let mut r = Random(seed);
    let mut b = PlanBuilder::new(0, 0);
    let num = b.primitive(TypeKind::Number);
    let flag = b.primitive(TypeKind::Bool);
    b.derive("example", num, Code { offset: 0, len: 0 });
    let mut p = b.plan().clone();
    let fields: Vec<_> = exact_plan_analysis::viewport::FIELDS
        .iter()
        .map(|&n| (n, num))
        .collect();
    let types = [
        num,
        b.record("wide", &fields),
        b.record("small", &[("accessibilityTextSize", flag)]),
        b.record("unknown", &[("other", num)]),
    ];
    let mut totals = [0u32; 5];
    for i in 0..1_000_000 {
        let address = r.address(i);
        totals[1] += keys(&address, i) as u32;
        let raw = r.program(i);
        let (lowered, found) = program(&mut p, &raw, i);
        totals[2] += lowered as u32;
        totals[3] += found as u32;
        totals[4] += resource(&mut r, i, b.plan(), types[i as usize % 4]) as u32;
        totals[0] += 1;
    }
    println!(
        "{}",
        json!({"seed":seed,"cases_per_entry":totals[0],"valid_keys":totals[1],"lowered":totals[2],"pk_find":totals[3],"decoded_values":totals[4],"stress":stress(), "tied_roots":tied_roots(seed), "lookups":lookup_cases(seed), "malformed_derive":malformed_derive()})
    );
}
