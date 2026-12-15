mod k {
    include!(env!("K_QUEUE"));
}
use std::io::{self, BufRead};
fn main() {
    let mut session = k::host::Session::new(1).unwrap();
    let mut cmd = 0;
    let mut held = 0;
    let mut reply = 0;
    let mut active = false;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if line == "new" {
            assert!(!active);
            session.restart();
            session.create(0).unwrap();
            assert_eq!(session.ticket(0).unwrap(), 0);
            assert_eq!(session.packet(0).unwrap(), 0);
            assert_eq!(session.held(0).unwrap(), 0);
            assert!(session.initial(0).unwrap());
            continue;
        }
        let mut tokens = line.split_whitespace();
        let [op, arg, value, v, hash, packet] =
            std::array::from_fn(|_| tokens.next().unwrap().parse::<u32>().unwrap());
        if op == 20 {
            let mut data = vec![0; v as usize];
            if hash != 0 {
                let hex = tokens.next().unwrap();
                for i in 0..hash as usize {
                    data[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
                }
            }
            for i in 0..packet {
                assert!(session.push(0, arg, value + i, &data).unwrap());
            }
            continue;
        }
        if op == 21 {
            assert!(session.control(0, arg).unwrap());
            continue;
        }
        if !active {
            cmd = session.drive(0, 0, 0).unwrap();
            active = true;
        }
        if op >= 4 {
            assert_eq!(cmd, op);
            if op <= 8 {
                assert_eq!(session.packet(0).unwrap(), arg as u64);
            }
            if op <= 7 {
                let mut data = vec![255; arg as usize];
                assert!(session.copy(0, &mut data).unwrap());
                assert_eq!(
                    data.iter()
                        .fold(0u32, |h, &b| h.wrapping_mul(31).wrapping_add(b.into())),
                    hash
                );
                reply = v;
            }
            cmd = session.drive(0, value, packet.into()).unwrap();
            continue;
        }
        active = false;
        if cmd == 11 {
            held = reply;
            assert_eq!(
                session.held(0).unwrap(),
                (1u64 << 32) | u64::from(session.ticket(0).unwrap())
            );
            cmd = 1;
        }
        if cmd == 12 {
            cmd = 1;
        }
        if cmd == 13 {
            cmd = 3;
            reply = held;
        }
        assert_eq!(cmd, op);
        if cmd == 3 {
            assert_eq!(session.ticket(0).unwrap(), arg);
            assert_eq!(reply, value);
        }
    }
    assert!(!active);
}
