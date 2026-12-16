// The driver inserts the pinned boot_clock and bracket_wall bodies verbatim.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn floats() -> usize {
    let edge = [
        -0.,
        0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        -1.,
        1.,
        2.,
        MAX_CLOCK_MS,
        MAX_CLOCK_MS + 1.,
        f64::MAX,
        -f64::MAX,
    ];
    let mut count = 0;
    let mut state = 0x1b7f_62ce_140d_7299u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from_bits(state)
    };
    let grid = edge.into_iter().flat_map(|x| {
        edge.into_iter()
            .flat_map(move |y| edge.into_iter().map(move |z| (x, y, z)))
    });
    for (x, y, z) in grid.chain((0..4096).map(|_| (random(), random(), random()))) {
        let same = |name: &str, got: f64, want: f64| {
            if !(got.is_nan() && want.is_nan()) {
                assert_eq!(got.to_bits(), want.to_bits(), "{name} {x:?} {y:?} {z:?}");
            }
        };
        same("wall", k::ao_wall(x, y).unwrap(), x * 1_000. - y);
        same("live", k::ao_live(x, y).unwrap(), x + y);
        same("offset", k::ao_offset(true, x).unwrap(), x);
        same("absent", k::ao_offset(false, x).unwrap(), 0.);
        same("base", k::ao_base(x, y).unwrap(), x - y);
        same("elapsed", k::ao_elapsed(x, y).unwrap(), (x - y).max(0.));
        same("deadline", k::ao_deadline(x, y).unwrap(), x + y);
        same(
            "leeway",
            k::ao_leeway(x, y, z).unwrap(),
            z.max((x - y).max(0.) / 10.),
        );
        assert_eq!(k::ao_due(x, y).unwrap(), x <= y, "due {x:?} {y:?}");
        let mut bytes = [0; 701];
        let boot = k::ao_boot(x, y).unwrap();
        match boot_clock(x, y) {
            Ok(v) => assert_eq!(boot, v.to_bits(), "boot {x:?} {y:?}"),
            Err(e) => {
                assert_eq!(boot, u64::MAX, "boot {x:?} {y:?}");
                let n = k::ao_diagnostic(1, (x + y).to_bits(), b"", b"", &mut bytes).unwrap();
                assert_eq!(&bytes[..n as usize], e.as_bytes(), "boot error {x:?} {y:?}");
            }
        }
        let mut samples = [x, y, y, z, z, x, 0., 3., 0., 4., 0., 2., 0., 2., 0., 9.].into_iter();
        let mut calls = 0;
        let (date, mid) = bracket_wall(&mut || samples.next().unwrap(), &mut || {
            calls += 1;
            UNIX_EPOCH + Duration::from_secs(calls)
        });
        let mut s = [0; 4];
        for (a, b) in [
            (x, y),
            (y, z),
            (z, x),
            (0., 3.),
            (0., 4.),
            (0., 2.),
            (0., 2.),
            (0., 9.),
        ] {
            if !k::ao_bracket(&mut s, a, b).unwrap() {
                break;
            }
        }
        assert_eq!(s[0], calls, "attempts {x:?} {y:?} {z:?}");
        assert_eq!(s[1] + 1, date.duration_since(UNIX_EPOCH).unwrap().as_secs());
        same("midpoint", f64::from_bits(s[3]), mid);
        let done = count % 2 == 0;
        let target = exact_scene::Target::new(3, 4, 5);
        let (r, expected) = exact_engine_api::scroll_observation(1, 2, target, x, y, done);
        let mut h = [0; 10];
        assert_eq!(
            k::ea_scroll(
                1,
                2,
                3,
                4,
                5,
                x.to_bits(),
                y.to_bits(),
                done,
                &mut bytes,
                &mut h
            )
            .unwrap(),
            0
        );
        assert_eq!(&bytes[..h[9] as usize], expected, "scroll {x:?} {y:?}");
        assert_eq!((h[6], h[7]), (r.kind.into(), r.phase.into()));
        count += 1;
    }
    count
}
