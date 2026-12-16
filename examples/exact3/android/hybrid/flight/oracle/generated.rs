#[cfg(test)]
pub(crate) fn compare() {
    use crate::{FixedMeasure, SafeAreaInsets, Viewport};
    use std::hint::black_box;
    mod k {
        include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let plan = contract::compile("component App\n  view\n    text \"A\"\n")
        .unwrap()
        .encode();
    let mut session = Session::boot(
        &plan,
        5,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    let mut state = 0x9efecc5815c648d9u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    if std::env::var("AH_MODE").unwrap() == "bench" {
        let mut out = String::new();
        let flight = FlightState::InFlight {
            flight_seq: random(),
            session: 5,
            revision: random(),
            generation: 1,
            whole: true,
            theme_only: true,
        };
        let s = flight.loan();
        let x = [0; 13];
        out += &format!(
            "# bytes rust_state {} k_query_state {} k_facts {} k_session_loan {}\n",
            std::mem::size_of_val(&flight),
            std::mem::size_of_val(&s),
            std::mem::size_of_val(&x),
            std::mem::size_of::<[u64; 18]>()
        );
        out += "# pair language nanoseconds checksum\n";
        for i in 0..10 {
            for j in 0..2 {
                let rust = (i + j) % 2 == 0;
                let start = std::time::Instant::now();
                let mut sum = 0u64;
                for _ in 0..1000000 {
                    let n = if rust {
                        black_box(flight).original_seq()
                    } else {
                        k::ah_flight_step(black_box(&s), 10, black_box(&x)).unwrap()
                    };
                    sum = sum.wrapping_add(n);
                }
                let ns = start.elapsed().as_nanos();
                assert_eq!(sum, s[1].wrapping_mul(1000000));
                if i != 0 {
                    out += &format!("{i} {} {ns} {sum}\n", if rust { "rust" } else { "k" });
                }
            }
        }
        std::fs::write(path, out).unwrap();
        return;
    }
    let mut counts = [0u32; 4];
    for i in 0..1000000 {
        let seq = random();
        let rev = random();
        let gen = random() as u32;
        let bits = random();
        let kind = bits % 8;
        let local = kind >= 4 || bits & 16 != 0;
        session.flight = if kind == 0 {
            FlightState::Idle
        } else {
            FlightState::InFlight {
                flight_seq: seq,
                session: 5,
                revision: rev,
                generation: gen,
                whole: bits & 32 != 0,
                theme_only: local,
            }
        };
        session.next_flight_seq = seq;
        session.pending_theme_refresh = bits & 64 != 0;
        session.need_whole_delta = bits & 128 != 0;
        session.seed_skip_encoder_reset_on_refuse = bits & 256 != 0;
        let id = [
            seq ^ ((kind == 1) as u64),
            rev ^ (((kind == 2) as u64) << 48),
            (gen ^ ((kind == 3) as u32)) as u64,
            0,
        ];
        let op = 2 + ((bits >> 9) & 1) as u32;
        let mut s = [0; 18];
        s[..13].copy_from_slice(&session.loan());
        let mut log = Observed::new(&session, op, id);
        let expected = if op == 2 {
            session.original_acknowledge_delta(id[0], id[1], id[2] as u32, &mut log)
        } else {
            session.original_refuse_delta(id[0], id[1], id[2] as u32, &mut log)
        };
        let mut action = k::ah_flight_drive(&mut s, op, &log.x[12..25], 0, 5, gen).unwrap() as u64;
        for (j, &want) in log.y.iter().enumerate() {
            assert_eq!(action, want, "{i} {op} {:?}", log.x);
            let ticket = s[14];
            action = k::ah_flight_drive(
                &mut s,
                want as u32,
                &log.x[25 + 13 * j..38 + 13 * j],
                ticket,
                5,
                gen,
            )
            .unwrap() as u64;
        }
        assert_eq!(action, expected as u64, "{i} {op} {:?}", log.x);
        assert_eq!(s[13], 0);
        assert_eq!(s[..13], session.loan(), "{i} {op} {:?}", log.x);
        counts[(op as usize - 2) * 2 + expected as usize] += 1;
    }
    std::fs::write(
        path,
        format!(
            "settle {} {} {} {} {}\n",
            counts.iter().sum::<u32>(),
            counts[0],
            counts[1],
            counts[2],
            counts[3]
        ),
    )
    .unwrap();
}
