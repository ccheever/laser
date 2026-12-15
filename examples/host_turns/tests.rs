use super::host::{Error::*, Session, Ticket};
const LEFT: u32 = 0;
const RIGHT: u32 = 1;
const APPLIED: u32 = 1;
const OLD_FRAME: u32 = 2;
const RETIRED_ROW: u32 = 3;
const DUPLICATE: u32 = 4;
const SUPERSEDED: u32 = 7;
const WRONG_STORE: u32 = 10;

fn open(s: &mut Session, i: u32, height: u32) {
    assert!(matches!(s.create(i), Ok(()) | Err(Occupied)));
    assert!(s.open(i, height).unwrap());
}

#[test]
fn lifecycle() {
    assert_eq!(super::delayed_measurement(), Ok(60));
    assert!(matches!(Session::new(0), Err(Bounds)));
    let mut s = Session::new(3).unwrap();
    assert_eq!(s.create(3), Err(Bounds));
    assert_eq!(s.height(u32::MAX), Err(Bounds));
    assert_eq!(s.destroy(3), Err(Bounds));
    assert_eq!(s.create(2), Ok(()));
    assert_eq!(s.create(2), Err(Occupied));
    assert_eq!(s.height(2), Ok(0));
    let denied = s.request(2).unwrap();
    assert_eq!(s.issued(2, &denied), Ok(false));
    assert_eq!(s.redeem(2, &denied, 100), Ok(5));
    assert_eq!(s.height(2), Ok(0));
}

#[test]
fn worker_returns_after_both_owners_have_gone() {
    let mut host = Session::new(2).unwrap();
    open(&mut host, LEFT, 32);
    let stale = host.request(LEFT).unwrap();
    let (release, go) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        go.recv().unwrap();
        (stale, 999)
    });
    host.restart();
    assert_eq!(host.height(LEFT), Err(Closed));
    open(&mut host, LEFT, 91);
    let current = host.request(LEFT).unwrap();
    release.send(()).unwrap();
    let (late, height) = worker.join().unwrap();
    assert_eq!(host.redeem(LEFT, &late, height), Err(WrongSession));
    assert_eq!(host.height(LEFT), Ok(91));
    drop(late);
    assert_eq!(host.redeem(LEFT, &current, 60), Ok(APPLIED));
    assert_eq!(host.height(LEFT), Ok(60));
    drop(host);

    let mut replacement = Session::new(2).unwrap();
    open(&mut replacement, LEFT, 91);
    let next = replacement.request(LEFT).unwrap();
    assert_eq!(replacement.redeem(LEFT, &current, 999), Err(WrongSession));
    assert_eq!(replacement.height(LEFT), Ok(91));
    assert_eq!(replacement.redeem(LEFT, &next, 61), Ok(APPLIED));
}

#[test]
fn destroy_then_reuse_a_slot_while_the_other_stays_live() {
    let mut s = Session::new(2).unwrap();
    assert!(matches!(s.request(LEFT), Err(Closed)));
    open(&mut s, LEFT, 32);
    open(&mut s, RIGHT, 91);
    let a = s.request(LEFT).unwrap();
    let b = s.request(RIGHT).unwrap();
    assert_eq!(s.redeem(RIGHT, &a, 999), Ok(WRONG_STORE));
    s.destroy(LEFT).unwrap();
    s.destroy(LEFT).unwrap();
    assert_eq!(s.redeem(LEFT, &a, 999), Err(Closed));
    open(&mut s, LEFT, 45);
    let fresh = s.request(LEFT).unwrap();
    assert_eq!(s.redeem(LEFT, &a, 999), Ok(WRONG_STORE));
    assert_eq!(s.height(LEFT), Ok(45));
    assert_eq!(s.height(RIGHT), Ok(91));
    assert_eq!(s.redeem(RIGHT, &b, 60), Ok(APPLIED));
    assert_eq!(s.redeem(LEFT, &fresh, 38), Ok(APPLIED));
    assert_eq!(s.redeem(LEFT, &fresh.clone(), 999), Ok(DUPLICATE));
    assert_eq!(s.height(LEFT), Ok(38));
    assert_eq!(s.height(RIGHT), Ok(60));
}

#[test]
fn row_frame_and_queue_are_independent() {
    let mut s = Session::new(2).unwrap();
    open(&mut s, LEFT, 32);
    let first = s.request(LEFT).unwrap();
    s.next_frame(LEFT).unwrap();
    let now = s.request(LEFT).unwrap();
    assert_eq!(s.redeem(LEFT, &first, 999), Ok(OLD_FRAME));
    s.replace(LEFT, 90).unwrap();
    assert_eq!(s.redeem(LEFT, &now, 999), Ok(RETIRED_ROW));
    s.next_frame(LEFT).unwrap();
    let previous = s.request(LEFT).unwrap();
    let latest = s.request(LEFT).unwrap();
    let denied = s.request(LEFT).unwrap();
    assert_eq!(s.issued(LEFT, &denied), Ok(false));
    assert_eq!(s.redeem(LEFT, &previous, 999), Ok(SUPERSEDED));
    assert_eq!(s.height(LEFT), Ok(90));
    assert_eq!(s.redeem(LEFT, &latest, 62), Ok(APPLIED));
    assert_eq!(s.height(LEFT), Ok(62));
}

#[test]
fn independent_hosts_have_independent_routes() {
    let mut a = Session::new(2).unwrap();
    let mut b = Session::new(2).unwrap();

    for i in 0..1000 {
        open(&mut a, LEFT, i);
        open(&mut b, LEFT, i + 1);
        let first = a.request(LEFT).unwrap();
        let second = b.request(LEFT).unwrap();
        assert_eq!(b.redeem(LEFT, &first, 999), Err(WrongSession));
        assert_eq!(b.height(LEFT), Ok(i + 1));
        assert_eq!(b.redeem(LEFT, &second, 23), Ok(APPLIED));
        assert_eq!(a.redeem(LEFT, &first, 24), Ok(APPLIED));
        a.restart();
        b.restart();
    }
}

#[test]
fn delayed_delivery_matches_unique_event_ids() {
    // Each identity is the event which created it. No wrapping slot numbers
    // or native handles are used by this independent model.
    struct View {
        opened: usize,
        frame: usize,
        row: usize,
        height: u32,
        requests: usize,
        latest: usize,
    }
    struct Envelope {
        route: usize,
        store: usize,
        frame: usize,
        row: usize,
        id: usize,
        spent: bool,
        token: Ticket,
    }
    let mut host = Session::new(2).unwrap();
    let mut route = 0;
    let mut stores: [Option<View>; 2] = [None, None];
    let mut mail: [Option<Envelope>; 16] = std::array::from_fn(|_| None);
    let mut seed = 0xca75_b019u32;
    let mut totals = [0; 9];
    let mut restarts = 0;
    for id in 1..=100_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let i = ((seed >> 9) & 1) as usize;
        let side = [LEFT, RIGHT][i];
        let slot = ((seed >> 12) & 15) as usize;
        let value = seed.rotate_left(11);
        match seed % 256 {
            0 => {
                route = id;
                restarts += 1;
                host.restart();
                stores = [None, None];
            }
            1..=4 => {
                stores[i] = None;
                host.destroy(side).unwrap();
            }
            5..=12 => {
                open(&mut host, side, value);
                stores[i] = Some(View {
                    opened: id,
                    frame: id,
                    row: id,
                    height: value,
                    requests: 0,
                    latest: 0,
                });
            }
            13..=32 => {
                let expected = stores[i].as_mut().ok_or(Closed).map(|s| {
                    s.frame = id;
                    s.requests = 0;
                    true
                });
                assert_eq!(host.next_frame(side), expected);
            }
            33..=40 => {
                let expected = stores[i].as_mut().ok_or(Closed).map(|s| {
                    s.row = id;
                    s.height = value;
                    true
                });
                assert_eq!(host.replace(side, value), expected);
            }
            41..=112 => {
                let result = host.request(side);
                match &mut stores[i] {
                    None => assert_eq!(result.err(), Some(Closed)),
                    Some(s) if s.requests >= 2 => {
                        assert_eq!(host.issued(side, &result.unwrap()), Ok(false));
                    }
                    Some(s) => {
                        s.requests += 1;
                        s.latest = id;
                        mail[slot] = Some(Envelope {
                            route,
                            store: s.opened,
                            frame: s.frame,
                            row: s.row,
                            id,
                            spent: false,
                            token: result.unwrap(),
                        });
                    }
                }
            }
            _ => {
                if let Some(message) = &mut mail[slot] {
                    let expected = match &mut stores[i] {
                        _ if message.route != route => Err(WrongSession),
                        None => Err(Closed),
                        Some(s) if message.store != s.opened => Ok(WRONG_STORE),
                        Some(s) if message.frame != s.frame => Ok(OLD_FRAME),
                        Some(s) if message.row != s.row => Ok(RETIRED_ROW),
                        Some(_) if message.spent => Ok(DUPLICATE),
                        Some(s) if message.id != s.latest => Ok(SUPERSEDED),
                        Some(s) => {
                            s.height = value;
                            message.spent = true;
                            Ok(APPLIED)
                        }
                    };
                    assert_eq!(
                        host.redeem(side, &message.token, value),
                        expected,
                        "event {id}"
                    );
                    totals[match expected {
                        Ok(APPLIED) => 0,
                        Err(WrongSession) => 1,
                        Ok(WRONG_STORE) => 2,
                        Ok(OLD_FRAME) => 3,
                        Ok(RETIRED_ROW) => 4,
                        Ok(DUPLICATE) => 5,
                        Ok(SUPERSEDED) => 6,
                        Err(Closed) => 8,
                        other => panic!("invalid reply {other:?}"),
                    }] += 1;
                }
            }
        }
        for (side, s) in [LEFT, RIGHT].into_iter().zip(&stores) {
            assert_eq!(
                host.height(side),
                s.as_ref().map(|s| s.height).ok_or(Closed),
                "after event {id}"
            );
        }
    }
    for (status, count) in [
        "applied",
        "wrong session",
        "wrong store",
        "old frame",
        "retired row",
        "duplicate",
        "superseded",
        "invalid",
        "closed",
    ]
    .into_iter()
    .zip(totals)
    {
        println!("{status} {count}");
        if status != "invalid" {
            assert!(count > 0);
        }
    }
    println!("100000 events, {restarts} replacements, 200000 height observations");
}
