fn literal(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{hex}\"")
}
fn inputs(a: &[u8], b: &[u8], c: &[u8], d: &[u8], e: &[u8], show: bool) {
    use std::str::from_utf8 as text;
    let profile = text(a)
        .ok()
        .zip(text(b).ok())
        .is_some_and(|(x, y)| profile_compatible(x, y));
    let action = text(c).map_or(0, |s| key(&s.to_owned()));
    let inline = text(d).is_ok_and(|s| matches!(parse_mode(s), Mode::Inline));
    let dims = text(e).ok().and_then(parse_dims);
    let ok = dims.is_some();
    let (x, y) = dims.unwrap_or((23, 19));
    #[cfg(linked)]
    {
        assert_eq!(
            ffi::tui_driver_profile(a, b).unwrap(),
            profile,
            "{a:?} {b:?}"
        );
        assert_eq!(ffi::tui_driver_key(c).unwrap(), action, "{c:?}");
        assert_eq!(ffi::tui_driver_inline(d).unwrap(), inline, "{d:?}");
        let mut out = [23, 19];
        assert_eq!(ffi::tui_driver_dims(e, &mut out).unwrap(), ok, "{e:?}");
        assert_eq!(out, [x as u64, y as u64], "{e:?}");
    }
    if show {
        println!(
            "\tif tui_driver_profile(running: {},required: {})!={profile}: return false",
            literal(a),
            literal(b)
        );
        println!(
            "\tif tui_driver_key(raw: {})!={action}: return false",
            literal(c)
        );
        println!(
            "\tif tui_driver_inline(raw: {})!={inline}: return false",
            literal(d)
        );
        println!(
            "\tif not tui_driver_pair(raw: {},ok: {ok},x: {x},y: {y}): return false",
            literal(e)
        );
    }
}
fn main() {
    let profiles = ["sqlite", "net", "basic", "", "NET"];
    let keys = [
        "Control+Alt+z",
        "Control+Alt+r",
        "Control+Alt+d",
        "Control+Alt+Z",
        "",
        "Control+Alt+zz",
    ];
    let modes = [
        "inline",
        "\tInLINE\n",
        "\u{2003}inline\u{3000}",
        "fullscreen",
        "inline!",
        "",
        "IN LINE",
    ];
    let dims = [
        "0x0",
        "1x1",
        "+1x+2",
        "3x4",
        "9x0",
        "00x09",
        "18446744073709551615x1",
        "18446744073709551616x1",
        "18446744073709551620x0",
        "1x18446744073709551615",
        "1x18446744073709551616",
        "1x",
        "x1",
        "1X2",
        "1xx2",
        "1x+",
        "0x-1",
        "1x3 ",
        " 2x4",
        "/x:",
        "9x:",
        "/x3",
        "x",
        "",
        "1",
        "1/2",
        "1:2",
        "1x3x4",
    ];
    if std::env::args().nth(1).is_some() {
        let mut x = 0x9a8b53423u64;
        let mut count = 0;
        for _ in 0..1_000_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let mut field = |list: &[&str]| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut s = list[(x >> 14) as usize % list.len()].as_bytes().to_vec();
                if x & 2 != 0 {
                    s.insert((x >> 22) as usize % (s.len() + 1), (x >> 40) as u8)
                }
                if x & 15 == 7 {
                    s.extend_from_slice(&x.to_le_bytes())
                }
                s
            };
            let (a, b, c, d, mut e) = (
                field(&profiles),
                field(&profiles),
                field(&keys),
                field(&modes),
                field(&dims),
            );
            if x & 1 != 0 {
                e = format!(
                    "{}{}x{}{}",
                    if x & 8 == 0 { "+" } else { "" },
                    x,
                    x >> 17,
                    if x & 64 == 0 { "x" } else { "" }
                )
                .into_bytes()
            }
            inputs(&a, &b, &c, &d, &e, false);
            count += 1;
        }
        println!(r#"{{"profile":{count},"key":{count},"mode":{count},"dims":{count}}}"#);
        return;
    }
    for (chunk, rows) in dims.chunks(7).enumerate() {
        println!("pub fn test_tui_driver_parse_{chunk}() -> bool:\n\tfacets fuel");
        for (j, s) in rows.iter().enumerate() {
            let i = chunk * 7 + j;
            inputs(
                profiles[(i / 5) % 5].as_bytes(),
                profiles[i % 5].as_bytes(),
                keys[i % 6].as_bytes(),
                modes[i % 7].as_bytes(),
                s.as_bytes(),
                true,
            )
        }
        inputs(&[255], b"net", &[255], &[255], &[255], true);
        inputs(&[255], b"basic", b"", b"", b"", true);
        inputs(b"sqlite", &[255], b"", b"", b"", true);
        println!("\treturn true\n");
    }
    for state in 0..4 {
        println!("pub fn test_tui_driver_state_{state}() -> bool:");
        for limit in [0u64, 20_000_001] {
            let deadline = Duration::from_nanos(limit);
            for i in 0..4 {
                let (fault, toast) = (i & 1 != 0, i & 2 != 0);
                for end in [0u64, 19_999_999, 20_000_000, 20_000_001, 20_000_002] {
                    let driver = Driver {
                        state: match state {
                            0 => DriverState::Idle,
                            1 => DriverState::Staging { deadline },
                            2 => DriverState::WaitingIdle(()),
                            _ => DriverState::Probation { deadline },
                        },
                        toast: toast.then_some(((), (), Duration::from_nanos(end))),
                        active_raster_kernel: Some(Kernel(fault)),
                    };
                    let n = driver
                        .next_deadline()
                        .map(|d| d.as_nanos() as u64)
                        .unwrap_or(u64::MAX);
                    #[cfg(linked)]
                    {
                        let sel =
                            ffi::tui_driver_deadline(state, fault, limit, toast, end).unwrap();
                        assert_eq!([u64::MAX, 0, limit, 20000000, end][sel as usize], n);
                    }
                    println!(
                        "\tif not tui_driver_time(state: {state},fault: {fault},limit: {limit},toast: {toast},end: {end},n: {n}): return false"
                    );
                    if end == 0 {
                        let (interacting, failed, expired) = (fault, toast, limit == 0);
                        let effect = driver.advance(interacting, vec![(); failed as usize]);
                        #[cfg(linked)]
                        assert_eq!(
                            ffi::tui_driver_advance(state, expired, interacting, failed).unwrap(),
                            effect
                        );
                        println!(
                            "\tif tui_driver_advance(state: {state},expired: {expired},interacting: {interacting},failed: {failed})!={effect}: return false"
                        );
                    }
                }
            }
        }
        println!("\treturn true");
    }
}
