#![allow(dead_code, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}

fn next(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

mod directory {
    use super::{k, next, Scope, ScopeKey, ViewId};
    use exact_game_core::{data::OrderedMap, Entity, Owner};
    type Key = (Scope, Owner, u32);
    struct Row {
        scope: Scope,
        owner: Owner,
        part: u32,
    }
    struct Store {
        keys: Directory,
        rows: Vec<Option<Row>>,
    }
    struct Users;
    impl Users {
        fn scope(sk: ScopeKey) -> u64 {
            sk.0.map_or(0, |v| u64::from(v.0) + 1)
        }
    }
    include!(concat!(env!("OUT_DIR"), "/directory.rs"));

    pub fn run(n: usize) -> usize {
        let mut state = 19941;
        let mut store = Store {
            keys: Directory::default(),
            rows: (0..128).map(|_| None).collect(),
        };
        let mut original = OrderedMap::<Key, u32>::new();
        let mut seen = 0;
        for i in 0..n {
            let x = next(&mut state) >> 25;
            let scope = match x % 4 {
                0 => None,
                1 => Some(ViewId(0)),
                2 => Some(ViewId(u32::MAX)),
                _ => Some(ViewId(19)),
            };
            let owner = if x & 4 == 0 {
                Owner::Entity(Entity {
                    index: x / 32,
                    generation: (x >> 3) & 1,
                })
            } else {
                Owner::Instance {
                    scope: (x & 1, u32::MAX),
                    key: vec![0, 255, (x >> 5) as u8].into(),
                }
            };
            let key = (scope, owner, x & 24);
            let pos = store.keys.seek(&store.rows, &key);
            let got = (pos.code == 2).then_some(pos.slot);
            let expected = original.get(&key).copied();
            assert_eq!(got, expected, "seek {i} {key:?}");
            if expected.is_none() {
                original.insert(key.clone(), x);
                store.keys.insert(&store.rows, &key, x);
                store.rows[x as usize] = Some(Row {
                    scope,
                    owner: key.1.clone(),
                    part: key.2,
                });
            } else if next(&mut state) >> 30 != 0 {
                assert_eq!(
                    store.keys.remove(&store.rows, &key),
                    original.remove(&key),
                    "erase {i} {key:?}"
                );
                store.rows[x as usize] = None;
            }
            if i % 127 == 0 {
                let want = original
                    .keys()
                    .filter(|k| k.0 == scope)
                    .cloned()
                    .collect::<Vec<_>>();
                let mut visits = 0;
                let list = store.scoped_keys(scope, i % 2 == 0, &mut visits);
                assert_eq!(list, want, "span {i} {key:?}");
            }
            seen += 1;
        }
        seen
    }
}

fn clips(n: usize) -> usize {
    let mut seed = 23317;
    let specials = [
        0u32, 0x80000000, 0x7f800000, 0xff800000, 0x7fc12345, 1, 0x80000001, 0x7f7fffff,
    ];
    let mut seen = 0;
    let mut valid = 0;
    while valid < n {
        let i = seen;
        let mut bits = [
            next(&mut seed),
            next(&mut seed),
            next(&mut seed) & 0x7fffffff,
            next(&mut seed) & 0x7fffffff,
            next(&mut seed),
        ];
        if i < 40 {
            bits = [1.0f32.to_bits(); 5];
            bits[i / 8] = specials[i % 8];
        }
        let [x, y, width, height, scale] = bits;
        let rect = [x, y, width, height].map(f32::from_bits);
        let mut table = [0; 385];
        let store = k::RcRecords {
            producer: 7,
            scope: 0,
            epoch: 4,
        };
        let issued = k::rc_clip_issue(
            &mut table,
            store,
            k::RcTile {
                x,
                y,
                width,
                height,
            },
            0,
        )
        .unwrap();
        let id = issued.id.slot;
        assert_eq!(issued.extent, id);
        seen += 1;
        assert_eq!(id != 0, valid_rect(rect), "clip #{i} {bits:x?}");
        if id == 0 {
            assert_eq!(table, [0; 385]);
            continue;
        }
        assert_eq!(&table[2..6], &bits[..4], "stored bits #{i}");
        let mut rust = ClipTable::default();
        let live = rust.alloc(rect, "clips", 7, 4);
        let slot = live.slot();
        assert_eq!(
            (
                issued.id.slot,
                issued.id.owner,
                issued.id.renderer,
                issued.id.generation
            ),
            (u32::from(slot), live.owner, live.renderer, live.generation)
        );
        let bounds = if i % 2 == 0 {
            [0, 0, u32::MAX, u32::MAX]
        } else {
            [3, 4, 129, 69]
        };
        let bounds = if i % 43 == 0 {
            [1, 2, u32::MAX, u32::MAX]
        } else {
            bounds
        };
        let expect = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rust.scissor(slot, bounds, f32::from_bits(scale))
                .map_or([0; 4], |r| [r.x, r.y, r.width, r.height])
        }))
        .ok();
        let [x, y, width, height] = bounds;
        let tile = k::RcTile {
            x,
            y,
            width,
            height,
        };
        let status = k::rc_clip_arithmetic(&table, id as u32, tile, scale).unwrap();
        let actual = std::panic::catch_unwind(|| clip_overflow(status))
            .ok()
            .map(|overflow| {
                if overflow {
                    return [0; 4];
                }
                let r = k::rc_scissor(&table, id as u32, tile, scale).unwrap();
                [r.x, r.y, r.width, r.height]
            });
        assert_eq!(actual, expect, "scissor #{i} {bits:x?} {bounds:?}");
        rust.free(live, "clips", 7, 4);
        assert!(k::rc_clip_edit(&mut table, store, &issued.id, true, false, tile).unwrap());
        assert_eq!(table[1], rust.slots[0].generation);
        valid += 1;
    }
    valid
}

fn records(n: usize) -> usize {
    let mut seed = 29128;
    let mut seen = 0;
    for i in 0..n {
        let mut mirror = [0; 80];
        let mut order = Vec::new();
        for j in 0..4 {
            let index = next(&mut seed);
            let present = index & 32 != 0;
            let payload = present.then_some(PayloadId {
                index,
                len: 1,
                generation: 0,
                owner: 7,
                renderer: 4,
            });
            let r = Record {
                pose: next(&mut seed),
                words: [next(&mut seed), next(&mut seed)],
                clip: (next(&mut seed) >> 24) % 65,
                payload,
                poses: None,
                sort: 0,
                count: None,
            };
            order.push(r.clip);
            let dst = &mut mirror[20 * j..20 * j + 20];
            assert!(k::rc_record_encode(
                r.pose, present, index, r.words[0], r.words[1], r.clip, dst
            )
            .unwrap());
            assert_eq!(dst, r.encode(), "record #{i} {j}");
        }
        let mut clips = ClipTable::default();
        clips.active_refs = 1;
        let store = Store {
            clips: Some(Box::new(clips)),
            order,
        };
        let (spans, ids) = split_spans(&store, vec![(0, 4)]);
        let mut page = k::RcClipPlan::default();
        let mut dst = [k::RcClipRun::default(); 2];
        let mut committed = vec![];
        loop {
            page = k::rc_clip_plan(
                true,
                &[4],
                &[0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0],
                &mirror,
                page,
                &mut dst,
            )
            .unwrap();
            assert_ne!(page.status, 3, "cut #{i} {:?}", store.order);
            committed.extend(
                dst[..page.used as usize]
                    .iter()
                    .map(|r| (r.start, r.end, r.slot)),
            );
            if page.status != 2 {
                break;
            }
        }
        assert_eq!(page.status == 1, !ids.is_empty(), "activation #{i}");
        let expected: Vec<_> = spans
            .into_iter()
            .enumerate()
            .map(|(j, (a, b))| (a, b, ids.get(j).copied().unwrap_or(0) as u32))
            .collect();
        assert_eq!(committed, expected, "cut #{i} {:?}", store.order);
        seen += 1;
    }
    seen
}

fn policy(n: usize) -> usize {
    let mut seed = 18819;
    let mut seen = 0;
    let names = [
        "",
        "\0",
        "a",
        "ab",
        "\n",
        "\u{10ffff}",
        "é",
        "a\0",
        "e\u{301}",
        "水",
        "\r\n",
    ];
    let pack = |list: &[&str]| {
        let mut out = vec![];
        for s in list {
            out.extend_from_slice(&(s.len() as u32).to_le_bytes());
            out.extend_from_slice(s.as_bytes());
        }
        out
    };
    for i in 0..n {
        let mut one = || names[next(&mut seed) as usize % names.len()];
        let samples = [one(), one(), one()];
        let reads = [one(), one(), one()];
        let s = &samples[..(i >> 2) % 4];
        let r = &reads[..i % 4];
        let check = next(&mut seed);
        let enabled = check & 1 != 0;
        let force = check & 2 != 0;
        let validate = check & 4 != 0;
        let a = (check >> 3) & 1;
        let b = (check >> 4) & 1;
        let empty = check & 0x1e0 != 0;
        let procedural = check & 0x1e00 != 0;
        let vertices = (check >> 13) % 17;
        let expected = admission::validate(
            s,
            r,
            a,
            b,
            enabled.then_some(0),
            force,
            validate,
            vertices,
            empty,
            procedural,
        );
        let header = k::RcRegistrationState {
            owner: check,
            renderer: u64::from(check) << 32,
            flags: 0,
        };
        let choice = k::rc_count_choose(header, 1, 0, 0, enabled).unwrap();
        let p = k::RcPipeline {
            role: a,
            layout: u32::from(!empty),
            procedural: procedural.into(),
            ..Default::default()
        };
        let got = k::rc_count_admit(
            header,
            1,
            &choice,
            &p,
            vertices,
            b,
            force,
            validate,
            &pack(s),
            &pack(r),
        )
        .unwrap();
        assert_eq!(got, expected, "policy #{i} {s:?} {r:?} {check}");
        seen += 1;
    }
    seen
}

include!(concat!(env!("OUT_DIR"), "/arithmetic.rs"));
fn main() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if ![
            "a counted pipeline has no vertex layout",
            "drew a pipeline of role",
            "drew a pipeline that samples",
        ]
        .iter()
        .any(|code| info.to_string().contains(code))
            && !info.to_string().contains("with overflow")
            && !info
                .to_string()
                .contains("counted vertices must be positive")
        {
            previous(info)
        }
    }));
    let n = std::env::var("RECORDS_TRIALS")
        .ok()
        .map(|x| x.parse().unwrap())
        .unwrap_or(1_000_000);
    let only = std::env::var("RECORDS_ONLY").unwrap_or_default();
    let mut report = vec![];
    for (name, run) in [
        ("indices", directory::run as fn(usize) -> usize),
        ("scissor", clips),
        ("record_cuts", records),
        ("policy", policy),
        ("batches", batches),
        ("leases", lease_cycles),
        ("notices", notices),
    ] {
        if only.is_empty() || name == only {
            report.push(format!("\"{name}\":{}", run(n)))
        }
    }
    assert!(!report.is_empty());
    println!("{{{}}}", report.join(","));
}
fn batches(n: usize) -> usize {
    let mut seed = 123_879;
    let normal = k::RcCheckedBatch {
        pipeline: 0,
        geometry: 8,
        indexed: 1,
        first: 9,
        count: 7,
        base_vertex: -3,
        scope: 5,
        ..Default::default()
    };
    let mut seen = 0;
    for i in 0..n {
        let mut pairs = Vec::new();
        for _ in 0..i % 10 {
            pairs.push(((next(&mut seed) >> 16) % 10, next(&mut seed) >> 22));
        }
        let accepted = i & 8 != 0;
        let vertices = if i % 113 == 0 {
            u32::MAX
        } else {
            next(&mut seed) >> 18
        };
        let mut expected = vec![];
        let overflow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            planning::draw(pairs.clone(), accepted, vertices, &mut expected)
        }))
        .is_err();
        let packed: Vec<_> = pairs
            .iter()
            .map(|&(pos, count)| (u64::from(pos) << 32) | u64::from(count))
            .collect();
        let mut nodes = [0; 60];
        let mut tree = k::rc_count_index(&packed, &mut nodes).unwrap();
        let spec = k::RcCountSpec {
            pipeline: 1,
            vertices,
            accepted: accepted.into(),
            deferred: 1,
            scan: 0,
        };
        let mut rows = [k::RcCountRequest::default(); 3];
        let mut got = Vec::new();
        let mut refused = false;
        'spans: for (mut at, end) in [(0, 3), (4, 9)] {
            loop {
                let page =
                    k::rc_count_page(&mut tree, &nodes, &normal, spec, at, end, &mut rows).unwrap();
                for row in &rows[..page.used as usize] {
                    let b = &row.batch;
                    got.push((
                        b.pipeline,
                        b.geometry,
                        b.indexed != 0,
                        b.deferred != 0,
                        (b.first, b.count, b.base_vertex),
                        (row.start, row.end),
                    ));
                }
                match page.status {
                    0 => break,
                    1 => {
                        refused = true;
                        break 'spans;
                    }
                    2 => {
                        assert!(page.next > at);
                        at = page.next
                    }
                    _ => panic!("counted #{i} {pairs:?}"),
                }
            }
        }
        let wanted: Vec<_> = expected
            .iter()
            .map(|b| {
                (
                    b.pipeline, b.geometry, b.indexed, b.deferred, b.range, b.spans[0],
                )
            })
            .collect();
        assert_eq!(
            (refused, got),
            (overflow, wanted),
            "batches #{i} {pairs:?} {vertices} {accepted}"
        );
        seen += 1;
    }
    seen
}

fn lease_cycles(n: usize) -> usize {
    let mut seed = 30261;
    let mut p = leases::Payloads {
        held: Vec::new(),
        runs: leases::Run(0),
        mirror: leases::Mirror,
    };
    let mut rows = Vec::new();
    for _ in 0..n {
        let index = next(&mut seed) % 31;
        let count = 1 + next(&mut seed) % 17;
        let producer = next(&mut seed);
        let epoch = u64::from(next(&mut seed)) << 32 | u64::from(next(&mut seed));
        let store = k::RcRecords {
            producer,
            scope: 0,
            epoch,
        };
        p.runs.0 = index;
        let mut original = p.allocate(count, producer, epoch);
        let held = rows.len() as u32;
        let extent = k::rc_payload_extent(held, index, count).unwrap();
        rows.resize(
            extent as usize,
            k::RcPayloadLease {
                generation: 999,
                length: 999,
            },
        );
        let mut id = k::rc_lease_issue(&mut rows, held, index, count, store).unwrap();
        assert_eq!(
            (id.index, id.generation, id.len, id.owner, id.renderer),
            (
                original.index,
                original.generation,
                original.len,
                original.owner,
                original.renderer
            )
        );
        assert_eq!(p.held.len(), rows.len());
        assert_eq!(
            p.named(original).is_some(),
            k::rc_lease_named(&rows, &id).unwrap()
        );
        p.give(original);
        assert!(k::rc_lease_give(&mut rows, index).unwrap());
        assert_eq!(
            p.named(original).is_some(),
            k::rc_lease_named(&rows, &id).unwrap()
        );
        original.index = next(&mut seed) % 64;
        id.index = original.index;
        assert_eq!(
            p.named(original).is_some(),
            k::rc_lease_named(&rows, &id).unwrap()
        );
        assert!(rows
            .iter()
            .zip(&p.held)
            .all(|(a, b)| (a.generation, a.length) == (b.0, b.1)));
    }
    n
}

fn notices(n: usize) -> usize {
    let mut seed = 91716;
    let mut page = k::RcNoticePage::default();
    let mut rows = [k::RcPoseNotice::default(); 7];
    let mut expected = vec![];
    let mut seen = 0;
    for i in 0..n {
        let flags = next(&mut seed) >> 16;
        let index = next(&mut seed);
        let draw = |f: u32| Draw {
            told_pose: f & 1 != 0,
            count: (f & 2 != 0).then_some(index),
        };
        let before = (flags & 16 != 0).then(|| Row {
            told_pose: flags & 1 != 0,
            record: draw(flags),
        });
        let mut rust = Seams { counted: vec![] };
        if before.as_ref().is_some_and(|r| r.record.count.is_some()) {
            rust.counted.push(index)
        }
        let mut members = [index, 0];
        let mut used = rust.counted.len();
        let change = rust.edit(index, draw(flags >> 2), before.as_ref());
        let edges = k::rc_seam_edges(
            flags & 4 != 0,
            flags & 17 == 17,
            flags & 8 != 0,
            flags & 18 == 18,
        )
        .unwrap();
        assert_eq!(edges & 1 != 0, change, "break {i} {flags}");
        if edges & 2 != 0 {
            used = k::rc_seam_member(&mut members, used as u32, index, flags & 8 != 0).unwrap()
                as usize;
        }
        assert_eq!(&members[..used], rust.counted, "member {i} {flags}");
        let kind = if change { 1 } else { (flags >> 6) % 4 };
        let slot = if kind >= 2 { index } else { 0 };
        let scope = if i % 3 == 0 { 0 } else { u64::from(index) + 1 };
        let added = flags & 4 != 0;
        let part = flags >> 9;
        let pose = next(&mut seed);
        assert!(k::rc_notice_append(
            &mut page, &mut rows, scope, pose, kind, slot, part, true, added
        )
        .unwrap());
        expected.push((scope, pose, kind, slot, part, added));
        if expected.len() == rows.len() || i + 1 == n {
            let count = expected.len() as u32;
            assert_eq!(
                k::rc_notice_drain(&mut page, count, count).unwrap(),
                u64::from(count)
            );
            for (j, item) in expected.drain(..).enumerate() {
                let r = rows[j];
                assert_eq!(r.change.owner as usize, j);
                let s = if r.view == 0 {
                    0
                } else {
                    u64::from(r.change.scope) + 1
                };
                assert_eq!(
                    (
                        s,
                        r.pose,
                        u32::from(r.kind),
                        r.index,
                        r.change.part,
                        r.change.removed == 0
                    ),
                    item,
                    "notice {i} {j}"
                );
                seen += 1;
            }
        }
    }
    seen
}
