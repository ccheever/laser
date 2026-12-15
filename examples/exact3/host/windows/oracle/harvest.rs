use exact_windows::Input;

// The test body (including the Contract fixtures) is copied below. Observe
// dispatch at the public boundary without substituting the display.
fn dispatch(
    host: &mut Host,
    input: Input,
    mut show: impl FnMut(Frame) -> Result<Frame, String>,
) -> Result<bool, String> {
    let (kind, a, b) = match input {
        Size(a, b) => (1, a, b),
        Down(a, b) => (2, a as u32, b as u32),
        Up(a, b) => (3, a as u32, b as u32),
        Cancel => (4, 0, 0),
        Wheel(a, b, _) => (5, a as u32, b as u32),
        Stroke(..) => (6, 0, 0),
        Expose => (7, 0, 0),
        Tick => (8, 0, 0),
        Close => (9, 0, 0),
    };
    let (w, h) = host.size();
    let stale = host.stale();
    let visible = host.presented().is_some();
    let mut shows = 0;
    let r = exact_windows::dispatch(host, input, |frame| {
        shows += 1;
        show(frame)
    });
    let status = match &r {
        Ok(true) => 10,
        Ok(false) => 11,
        Err(e) if e.contains("text services") => 17,
        Err(_) => 18,
    };
    println!(
        "VECTOR {kind} {a} {b} {w} {h} {stale} {visible} {shows} {status} {} {}",
        (a as i32 as f32).to_bits(),
        (b as i32 as f32).to_bits()
    );
    r
}

#[test]
fn boundaries() {
    let mut host = boot();
    dispatch(&mut host, Tick, Ok).unwrap();
    for (x, y) in [(0, 1), (1, 0), (320, 240), (320, 241), (321, 241)] {
        dispatch(&mut host, Size(x, y), Ok).unwrap();
    }
    let mut seed = 12345678u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        dispatch(
            &mut host,
            Down((seed % 300) as i32, (seed % 200) as i32),
            Ok,
        )
        .unwrap();
        dispatch(&mut host, Cancel, Ok).unwrap();
    }
    dispatch(&mut host, Expose, |_| Err("replay".into())).unwrap_err();
    dispatch(&mut host, Size(322, 242), |_| Err("lost surface".into())).unwrap_err();
    dispatch(&mut host, Tick, Ok).unwrap();
}

#[test]
fn plan_fixture() {
    let plan = contract::compile(include_str!("tally.contract")).unwrap();
    std::fs::write(
        std::path::Path::new(&std::env::var("TMPDIR").unwrap()).join("tally.plan"),
        plan.encode(),
    ).unwrap();
}

#[test]
fn signed_pointer() {
    let mut host = boot();
    for (x, y) in [(-1, 5), (0, 5), (1, -5), (i32::MIN, i32::MAX)] {
        dispatch(&mut host, Down(x, y), Ok).unwrap();
        dispatch(&mut host, Cancel, Ok).unwrap();
    }
}
