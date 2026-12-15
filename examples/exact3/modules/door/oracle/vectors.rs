include!("extra.rs");
include!("calls.rs");
include!("lease.rs");
include!("origins.rs");

fn main() {
    extra();
    scope_cases();
    predicates();
    lifecycle();
    buffers();
    calls();
    leases();
    views();
    handles();
    latest();
    lossless();
    tolerant();
    for origin in ORIGINS {
        println!(
            "origin {} {}",
            origin as u32,
            origin.allows_interactive_auth()
        );
    }
}

use exact_module_door::handles::{HandleId, HandleTable};
use exact_module_door::streams::*;
use exact_module_door::{Binding, DoorError};

fn start(name: &str) {
    println!("case {name}")
}
fn step(op: u32, x: &[u64], expected: u64) {
    println!("{} {} {:?}", op, expected, x);
}
fn field(row: u64, col: u64, expected: u64) {
    step(0, &[row, col], expected)
}

fn handles() {
    start("handles");
    let mut table = HandleTable::default();
    for s in [1, 2, 1, 1] {
        let id = table.allocate(
            "media-track",
            "@exact/demo",
            "default",
            Binding::Double,
            s,
            1,
        );
        step(10, &[0, 1, 2, 3, 0, s, 1], id.0);
    }
    for (id, s, g, k, bridge) in [
        (1, 1, 1, 1, false),
        (1, 1, 1, 1, true),
        (1, 2, 1, 1, true),
        (1, 1, 2, 1, true),
        (1, 1, 1, 4, true),
        (0, 1, 1, 1, true),
    ] {
        let kind = if k == 1 { "media-track" } else { "wrong" };
        let result = table.validate_for_consumer(HandleId(id), kind, s, g, Binding::Real, bridge);
        let tag = match &result {
            Ok(_) => 4,
            Err(DoorError::HandleMismatch { reason }) if reason.contains("bridge") => 3,
            Err(DoorError::HandleMismatch { reason }) if reason.contains("kind") => 2,
            Err(DoorError::HandleMismatch { reason }) if reason.contains("stale") => 1,
            Err(DoorError::HandleMismatch { reason }) if reason.contains("released") => 0,
            other => panic!("{other:?}"),
        };
        if let Err(DoorError::HandleMismatch { reason }) = &result {
            if tag == 3 {
                println!("message 31 {reason}");
            }
        }
        step(12, &[id, s, g, k, 2, bridge as u64], tag);
        if let Ok(h) = result {
            field(0, 7, h.ref_count.into());
            field(0, 4, h.binding as u64);
        }
    }
    for (id, s, g) in [(1, 2, 1), (1, 1, 2), (1, 1, 1), (42, 1, 1)] {
        let tag = match table.retain(HandleId(id), s, g) {
            Ok(n) => n.into(),
            Err(DoorError::HandleMismatch { reason }) if reason.contains("unknown") => 0,
            Err(DoorError::HandleMismatch { .. }) => 1,
            e => panic!("{e:?}"),
        };
        step(11, &[id, s, g], tag);
    }
    for id in [1, 1, 1] {
        step(13, &[id], table.release(HandleId(id)) as u64);
    }
    let before = table.released_order().len();
    let released = table.destroy_session(1);
    step(14, &[1], before as u64);
    step(1, &[10], table.active_count() as u64);
    step(1, &[11], (before + released.len()) as u64);
    for (i, id) in table.released_order().iter().enumerate() {
        step(15, &[i as u64], id.0)
    }
}
fn latest() {
    for (name, mode, w) in [
        ("latest", HostClockMode::HeadlessSessionClock, 16),
        ("frame", HostClockMode::GraphicalFrame, 0),
        ("saturate", HostClockMode::HeadlessSessionClock, 0),
    ] {
        start(name);
        let mut s = LatestValueStream::new(mode, w);
        step(20, &[mode as u64, w as u64], 1);
        step(22, &[100], s.on_clock(100).unwrap_or(0));
        let mut prev = 0;
        for (now, v) in [(10, 1), (15, 2), (20, 3)] {
            s.push(now, v);
            step(21, &[now, v], prev);
            prev = v;
            field(1, 4, s.armed_deadline_ms().is_some() as u64);
            field(1, 3, s.armed_deadline_ms().unwrap_or(0));
        }
        for now in [25, 26] {
            step(22, &[now], s.on_clock(now).unwrap_or(0));
        }
        step(23, &[], s.on_display_frame().unwrap_or(0));
        s.push(u64::MAX, 4);
        step(21, &[u64::MAX, 4], 0);
        field(1, 3, s.armed_deadline_ms().unwrap_or(0));
        step(22, &[u64::MAX], s.on_clock(u64::MAX).unwrap_or(0));
        let last = s.on_display_frame().unwrap_or(0);
        step(23, &[], last);
        s.push(3, 5);
        step(21, &[3, 5], 0);
        s.end();
        step(24, &[], 5);
        field(1, 5, s.is_ended() as u64);
        s.push(4, 6);
        step(21, &[4, 6], 0);
        step(23, &[], s.on_display_frame().unwrap_or(0));
    }
}
fn refusal(tag: u64) -> Result<(), StreamRefusal> {
    match tag {
        1 => Err(StreamRefusal::DoorSuspended),
        2 => Err(StreamRefusal::CommitRefused("owner-retired".into())),
        _ => Ok(()),
    }
}
fn lossless() {
    for (name, cap) in [("lossless", 2), ("overflow", 1), ("clean", 0)] {
        start(name);
        let mut s = LosslessStream::new(cap);
        step(30, &[0, cap as u64], 2);
        for v in [10, 20] {
            if cap == 0 && v == 20 {
                s.end_clean();
                step(35, &[], 0);
            }
            let status = match s.push(v) {
                Ok(()) => {
                    if cap == 0 && v == 20 {
                        1
                    } else {
                        0
                    }
                }
                Err(DoorError::OverflowError { capacity }) => {
                    assert_eq!(capacity, 1);
                    2
                }
                e => panic!("{e:?}"),
            };
            step(31, &[v], status);
        }
        for (n, tag) in [(2, 1), (1, 0), (0, 2), (1, 0)] {
            let mut offered = vec![];
            let res = s.drain_batch(n, |b| {
                offered.extend_from_slice(b);
                refusal(tag)
            });
            step(32, &[n as u64], offered.len() as u64);
            for (i, v) in offered.iter().enumerate() {
                step(33, &[n as u64, i as u64], 1);
                field(0, 0, *v);
            }
            if !offered.is_empty() {
                step(34, &[n as u64, tag, 9], res.unwrap_or(offered.len()) as u64);
            }
            field(2, 1, s.pending_len() as u64);
            match s.terminal_error() {
                Some(DoorError::CommitRefused { cause }) => {
                    assert_eq!(cause, "owner-retired");
                    field(1, 6, 3);
                    field(1, 7, 9);
                }
                Some(DoorError::OverflowError { .. }) => field(1, 6, 2),
                None => field(1, 6, if cap == 0 { 1 } else { 0 }),
                e => panic!("{e:?}"),
            }
        }
    }
}
fn tolerant() {
    for (name, cap) in [("tolerant", 2), ("random", 3), ("tiny", 0)] {
        start(name);
        let mut s = LossTolerantStream::new(cap);
        step(30, &[1, cap as u64], 2);
        let mut seed = 0x5eed_u32;
        for i in 0..if cap == 2 { 6 } else { 32 } {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if i == 26 {
                s.end();
                step(35, &[], 0);
            }
            if i < 4 || (i >= 6 && seed % 3 != 0) {
                let v = 100 * (i + 1);
                step(31, &[v], s.push(v));
            } else {
                let n = if i < 6 { 4 } else { (seed >> 24) as usize % 5 };
                let tag = if i == 4 {
                    1
                } else if i == 24 {
                    2
                } else {
                    0
                };
                let mut offered = vec![];
                let res = s.drain_batch(n, |b| {
                    offered.extend_from_slice(b);
                    refusal(tag)
                });
                step(32, &[n as u64], offered.len() as u64);
                for (j, rec) in offered.iter().enumerate() {
                    let args = [n as u64, j as u64];
                    match *rec {
                        LossTolerantRecord::Gap {
                            dropped_count,
                            first_lost_seq,
                            last_lost_seq,
                            delivery_seq,
                        } => {
                            step(33, &args, 2);
                            for (c, v) in
                                [dropped_count, delivery_seq, first_lost_seq, last_lost_seq]
                                    .into_iter()
                                    .enumerate()
                            {
                                field(0, c as u64, v);
                            }
                        }
                        LossTolerantRecord::Item {
                            producer_seq,
                            delivery_seq,
                            value,
                        } => {
                            step(33, &args, 1);
                            field(0, 0, value);
                            field(0, 1, producer_seq);
                            field(0, 2, delivery_seq);
                        }
                    }
                }
                if !offered.is_empty() {
                    step(34, &[n as u64, tag, 9], res.unwrap_or(offered.len()) as u64);
                }
            }
            step(36, &[], s.has_pending_gap() as u64);
        }
    }
}

fn views() {
    use exact_module_door::views::*;
    use exact_module_schema::ViewReplayPolicy::*;
    use serde_json::json;
    start("view");
    let mut gate = ViewCommandGate::default();
    let t = ViewIncarnation {
        session_id: 1,
        generation: 1,
        view_id: 7,
        incarnation: 1,
    };
    step(40, &[1, 1, 7, 1], 1);
    step(40, &[1, 1, 7, 1], 1);
    let inputs = [
        (false, "shutter", json!({}), Once),
        (true, "shutter", json!({}), Once),
        (true, "setMode", json!({"m":"hdr"}), ReplaySafe),
        (true, "setZoom", json!({"z":1.5}), CoalesceLatest),
        (true, "setZoom", json!({"z":2.5}), CoalesceLatest),
    ];
    for (i, (ok, name, payload, replay)) in inputs.into_iter().enumerate() {
        let v = gate.record_on_commit(ok, t, 2, name, payload, replay);
        step(
            41,
            &[
                1,
                2,
                [1, 1, 2, 3, 3][i],
                i as u64 + 1,
                replay as u64,
                ok as u64,
            ],
            v.map_or(0, |x| x.command_seq),
        );
        step(46, &[], gate.pending_len() as u64);
    }
    for rev in [1, 2, 3] {
        let result = if rev == 3 {
            gate.replay_for_restore(t)
        } else {
            gate.acknowledge_mount_revision(t, rev)
        };
        step(
            if rev == 3 { 45 } else { 42 },
            &[1, rev],
            result.len() as u64,
        );
        for (i, item) in result.iter().enumerate() {
            step(5, &[44, i as u64, 0], item.command_seq);
            step(
                5,
                &[44, i as u64, 4],
                if item.payload == json!({}) {
                    2
                } else if item.payload == json!({"m":"hdr"}) {
                    3
                } else {
                    5
                },
            );
        }
    }
    for rev in [3, 4, 5] {
        let result =
            gate.record_on_commit(true, t, rev, "setMode", json!({"m":"night"}), ReplaySafe);
        step(
            41,
            &[1, rev, 2, 6, 1, 1],
            result.map_or(0, |v| v.command_seq),
        );
        if rev == 3 {
            step(44, &[], gate.on_plan_reload().len() as u64);
        }
        if rev == 4 {
            step(43, &[1], gate.retire_incarnation(t).len() as u64);
        }
    }
    for (i, d) in gate.discarded().iter().enumerate() {
        println!("message {} {}", 26 - i, d.reason);
        step(5, &[43, i as u64, 0], d.command_seq);
        step(
            5,
            &[43, i as u64, 2],
            match d.reason.as_str() {
                "target incarnation retired before delivery" => 1,
                "incarnation retired before mount acknowledgement" => 2,
                "plan reloaded before delivery" => 3,
                _ => panic!(),
            },
        );
    }
    start("view_targets");
    let mut gate = ViewCommandGate::default();
    let targets = [
        t,
        ViewIncarnation { session_id: 2, ..t },
        ViewIncarnation { generation: 2, ..t },
        ViewIncarnation { view_id: 0, ..t },
        ViewIncarnation {
            incarnation: 2,
            ..t
        },
    ];
    for (i, v) in targets.iter().enumerate() {
        step(
            40,
            &[v.session_id, v.generation, v.view_id, v.incarnation],
            1 + i as u64,
        );
    }
    for (id, name, replay) in [
        (1, 10, CoalesceLatest),
        (2, 10, CoalesceLatest),
        (1, 11, CoalesceLatest),
        (1, 10, Once),
        (3, 10, ReplaySafe),
        (4, 10, CoalesceLatest),
        (5, 10, CoalesceLatest),
        (1, 11, CoalesceLatest),
    ] {
        let v = gate
            .record_on_commit(true, targets[id - 1], 1, name.to_string(), json!(1), replay)
            .unwrap();
        step(
            41,
            &[id as u64, 1, name, 1, replay as u64, 1],
            v.command_seq,
        );
        step(46, &[], gate.pending_len() as u64);
    }
    for (i, v) in targets.into_iter().enumerate() {
        for (op, items) in [
            (45, gate.replay_for_restore(v)),
            (42, gate.acknowledge_mount_revision(v, 1)),
        ] {
            step(op, &[1 + i as u64, 1], items.len() as u64);
            for (j, item) in items.iter().enumerate() {
                step(5, &[44, j as u64, 0], item.command_seq);
            }
        }
    }
    start("snapshot");
    let mut snapshots = PublishedSnapshots::default();
    snapshots.publish("p", "x", json!(77));
    step(47, &[1, 99, 77], 0);
    step(49, &[], snapshots.snapshot_map().len() as u64);
    snapshots.freeze_turn();
    step(48, &[], 0);
    snapshots.freeze_turn();
    step(48, &[], 0);
    step(
        49,
        &[1, 99],
        snapshots.read("p", "x").unwrap().as_u64().unwrap(),
    );
    for i in [3, 4, 5] {
        snapshots.publish("p", "n", json!(i));
        step(47, &[1, 2, i], 0);
        step(49, &[], snapshots.snapshot_map().len() as u64);
        step(
            49,
            &[1, 2],
            snapshots.read("p", "n").map_or(0, |v| v.as_u64().unwrap()),
        );
        if i != 4 {
            snapshots.freeze_turn();
            step(48, &[], 0);
        }
    }
    step(
        49,
        &[1, 2],
        snapshots.read("p", "n").unwrap().as_u64().unwrap(),
    );
}
