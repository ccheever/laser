include!("win.rs");
mod mock;
mod port;
mod stock;
use exact_windows::{Frame, Input};
use std::sync::{atomic::Ordering, mpsc};
use windows_sys::Win32::Foundation::RECT;

type Callback = fn(u32, usize, isize) -> isize;
type Draw = fn(&Frame) -> Result<(), String>;
type Run = fn(exact_plan::Plan) -> Result<(), String>;
#[derive(Debug, PartialEq, Eq)]
struct ResultRow {
    answer: isize,
    calls: u64,
    event: [u32; 5],
    rect: [i32; 5],
    attached: bool,
}

fn row(input: Input) -> [u32; 5] {
    use Input::*;
    match input {
        Close => [1, 0, 0, 0, 0],
        Size(w, h) => [2, w, h, 0, 0],
        Down(x, y) => [3, x as u32, y as u32, 0, 0],
        Up(x, y) => [4, x as u32, y as u32, 0, 0],
        Cancel => [5, 0, 0, 0, 0],
        Expose => [6, 0, 0, 0, 0],
        Wheel(x, y, d) => [7, x as u32, y as u32, d.to_bits(), 0],
        Stroke(name, held, repeat) => {
            let id = [
                "ArrowLeft",
                "ArrowRight",
                "ArrowUp",
                "ArrowDown",
                "Tab",
                "Enter",
                "Escape",
                " ",
                "Home",
                "End",
                "PageDown",
                "PageUp",
                "BrowserBack",
            ]
            .iter()
            .position(|k| *k == name)
            .unwrap();
            [
                8,
                id as u32 + 1,
                held.shift as u32
                    + 2 * held.control as u32
                    + 4 * held.alt as u32
                    + 8 * held.meta as u32,
                repeat as u32,
                0,
            ]
        }
        Tick => panic!("unexpected Tick"),
    }
}

fn invoke(
    f: Callback,
    msg: u32,
    wp: u64,
    lp: u32,
    bits: u32,
    tx: &mpsc::Sender<Input>,
    rx: &mpsc::Receiver<Input>,
) -> ResultRow {
    let r = if bits & 512 != 0 {
        let (lo, hi) = (i32::MIN, i32::MAX);
        let (left, top, right, bottom) = match lp {
            0 => (lo, hi, hi, lo),
            1 => (0, hi, hi, lo),
            2 => (0, 0, hi, lo),
            _ => (-1, 0, hi, lo),
        };
        RECT {
            left,
            top,
            right,
            bottom,
        }
    } else {
        RECT {
            left: -51,
            top: 70,
            right: 101,
            bottom: 400,
        }
    };
    let arg = if msg == 736 {
        &r as *const _ as isize
    } else {
        lp as i32 as isize
    };
    mock::reset(
        if bits & 32 == 0 {
            0
        } else {
            tx as *const _ as isize
        },
        bits,
        0,
    );
    let answer = f(msg, wp as usize, arg);
    let trace = mock::take();
    let event = rx.try_recv().map(row).unwrap_or_default();
    assert!(rx.try_recv().is_err());
    ResultRow {
        answer,
        event,
        rect: trace.rect,
        calls: trace.calls,
        attached: trace.saved != 0,
    }
}

const MESSAGES: [u32; 20] = [
    0,
    16,
    17,
    22,
    32769,
    130,
    15,
    5,
    736,
    513,
    514,
    533,
    8,
    31,
    522,
    256,
    260,
    32768,
    32770,
    u32::MAX,
];
const KEYS: [u64; 17] = [
    37,
    39,
    38,
    40,
    9,
    13,
    27,
    32,
    36,
    35,
    34,
    33,
    166,
    0,
    1,
    65,
    65536 + 37,
];

fn fixed() -> Vec<(u32, u64, u32, u32)> {
    let mut cases = Vec::new();
    for m in MESSAGES {
        cases.push((m, 1, 0xffff8000, 255));
    }
    for l in [0x80007fff, 0x7fff8000, 0xffff0000, 0x0000ffff] {
        for m in [5, 513, 514] {
            cases.push((m, 0, l, 32));
        }
    }
    for key in KEYS {
        cases.push((256, key, 0, 32));
    }
    for mask in [0, 1, 2, 4, 8, 16, 31] {
        cases.push((256, 37, 1 << 30, 32 | mask));
        cases.push((260, 37, 1 << 30, 32 | mask));
    }
    for delta in [0, 1, 120, 0x7fff, 0x8000, 0xffff] {
        cases.push((522, delta << 16, 0x8000ffff, 160));
    }
    cases.extend([
        (522, 0, 0, 32),
        (16, 0, 0, 0),
        (22, 0, 0, 32),
        (22, 1 << 32, 0, 32),
        (5, (1 << 32) + 1, 0xfffe0001, 32),
        (260, 166, 1 << 30, 63),
        (256, 166, (1 << 30) - 1, 32),
        (256, 9, 0, 288),
        (514, 0, 0, 96),
    ]);
    cases
}

fn hits(name: &str) -> u32 {
    let i = SYMBOLS.iter().position(|s| *s == name).unwrap();
    HITS[i].load(Ordering::Relaxed)
}

fn effects(
    run: Run,
    draw: Draw,
    require: bool,
) -> Vec<(u32, Result<(), String>, mock::Trace, u32)> {
    let mut outcomes = vec![];
    mock::FAIL_PAINT.store(0, Ordering::SeqCst);
    for stage in [0, 1, 2, 4] {
        mock::reset(0, 0, stage);
        let frame = Frame::new(73, 51, 0xffaabbcc);
        let before = hits("paint");
        let ans = draw(&frame);
        assert!(
            !require || hits("paint") > before,
            "no K paint return for stage {stage}"
        );
        outcomes.push((stage, ans, mock::take(), 0));
    }
    for stage in [1, 21, 2, 3, 4, 5, 6, 9, 19, 0, 20] {
        let plan = exact_plan::Plan::decode(include_bytes!("tally.plan")).unwrap();
        mock::STOP.store(0, Ordering::SeqCst);
        mock::FAIL_PAINT.store((stage == 20) as u32, Ordering::SeqCst);
        mock::reset(0, 0, stage);
        let before = hits("window");
        let ans = run(plan);
        assert!(
            !require || hits("window") > before,
            "no K window return for stage {stage}"
        );
        let mut trace = mock::take();
        trace.saved = 0; // the sender's address belongs to the host
        outcomes.push((stage, ans, trace, mock::STOP.load(Ordering::SeqCst)));
    }
    outcomes
}

fn compare_times(a: f64, b: f64) {
    assert_eq!(
        bits(stock::delay(a, b)),
        bits(port::delay(a, b)),
        "wait({a:?},{b:?})"
    );
    assert_eq!(
        bits(stock::millis(a)),
        bits(port::millis(a)),
        "clock({a:?})"
    );
}

static CHANGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
fn changed(name: &str) -> bool {
    CHANGE.get().is_some_and(|s| s == name)
}

// Reproduce the marker-only procedure from the independent audit.
fn discarded_event(msg: u32, wp: usize, lp: isize) -> isize {
    let _ = ffi::win_event(0, msg, wp as u64, lp as u32, 0, &mut [0; 10]).unwrap();
    stock::callback(msg, wp, lp)
}

fn verify_use(mode: &str, name: String) {
    let discard = mode == "discard";
    CHANGE.set(name.clone()).unwrap();
    let before = hits(&name);
    let used = match name.as_str() {
        "event" => {
            let (tx, rx) = mpsc::channel();
            let cb = if discard {
                discarded_event
            } else {
                port::callback
            };
            let actual = invoke(cb, 16, 0, 0, 32, &tx, &rx);
            let stock = invoke(stock::callback, 16, 0, 0, 32, &tx, &rx);
            let altered = ResultRow {
                answer: 1,
                calls: 0,
                event: [0; 5],
                rect: [0; 5],
                attached: true,
            };
            assert_eq!(stock.event[0], 1);
            assert!(actual == stock || actual == altered);
            actual == altered
        }
        "time" | "wait" => {
            let (altered, stock, expected) = if name == "time" {
                (port::millis(1.0), stock::millis(1.0), 11.0)
            } else {
                (
                    port::delay(2000.0, 1000.0),
                    stock::delay(2000.0, 1000.0),
                    12.0,
                )
            };
            let actual = if discard { stock } else { altered };
            actual == expected
        }
        "paint" => {
            mock::reset(0, 0, 0);
            let frame = Frame::new(73, 51, 0xffaabbcc);
            let port = port::draw(&frame);
            let actual = if discard { stock::draw(&frame) } else { port };
            actual == Err("could not display the window frame".to_owned())
        }
        _ => {
            let (stage, expected) = match name.as_str() {
                "window" => (21, Ok(())),
                "fault" => (21, Err("!leInitialize failed (0x8007000e)".to_owned())),
                "engine" => (20, Ok(())),
                "frame" => (0, Err("presenter stopped".to_owned())),
                "unwind" => (0, Err("engine panicked".to_owned())),
                _ => panic!("missing reply test for {name}"),
            };
            let run = |f: Run| {
                mock::reset(0, 0, stage);
                mock::FAIL_PAINT.store((stage == 20) as u32, Ordering::SeqCst);
                f(exact_plan::Plan::decode(include_bytes!("tally.plan")).unwrap())
            };
            let stock = run(stock::run);
            assert_ne!(stock, expected);
            let port = run(port::run);
            let actual = if discard { stock } else { port };
            actual == expected
        }
    };
    assert!(hits(&name) > before, "missing K return from {name}");
    println!("{mode} {name} observed {used}");
    if !used {
        std::process::exit(1);
    }
}

fn dpi() {
    let (tx, rx) = mpsc::channel();
    for index in 0..4 {
        let run = |cb| invoke(cb, 736, 0, index, 32 | 512, &tx, &rx);
        let expected = run(stock::callback);
        assert_eq!(expected, run(port::callback));
        let checked: bool = include!("overflow.rs");
        if index == 0 {
            if checked {
                assert_eq!(expected.rect, [0, 0, 0, 0, 1]);
            } else {
                assert_eq!(expected.rect, [i32::MIN, i32::MAX, -1, 1, 20]);
            }
        }
        println!("rectangle {index} {:?}", expected.rect);
    }
}

fn bits(v: f64) -> u64 {
    if v.is_nan() {
        f64::NAN.to_bits()
    } else {
        v.to_bits()
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "dpi" {
        return dpi();
    }
    if mode == "alter" || mode == "discard" {
        return verify_use(&mode, std::env::args().nth(2).unwrap());
    }
    let control = std::env::args().nth(1).as_deref() == Some("stock");
    let (cb, run, draw): (Callback, Run, Draw) = if control {
        (stock::callback, stock::run, stock::draw)
    } else {
        (port::callback, port::run, port::draw)
    };
    let (tx, rx) = mpsc::channel();
    for (m, w, l, b) in fixed() {
        let got = invoke(stock::callback, m, w, l, b, &tx, &rx);
        let before = hits("event");
        assert_eq!(
            got,
            invoke(cb, m, w, l, b, &tx, &rx),
            "event {m} {w} {l} {b}"
        );
        assert!(
            control || hits("event") > before,
            "no K event return for {m}"
        );
        let [kind, a, c, d, _] = got.event;
        println!(
            "VECTOR {m} {w} {l} {b} {} {} {kind} {a} {c} {d} {}",
            got.answer, got.calls, got.attached
        );
    }
    let stock_effects = effects(stock::run, stock::draw, false);
    let adapted = effects(run, draw, !control);
    for (a, b) in stock_effects.iter().zip(&adapted) {
        assert_eq!(a, b);
    }
    assert_eq!(stock_effects.len(), adapted.len());
    println!("effects {}", adapted.len());
    let special = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -1.,
        1.,
        f64::MAX,
    ];
    if !control {
        let before = (hits("time"), hits("wait"));
        for &a in &special {
            for &b in &special {
                compare_times(a, b);
            }
        }
        let count = special.len().pow(2) as u32;
        assert_eq!(
            (hits("time"), hits("wait")),
            (before.0 + count, before.1 + count)
        );
    }
    // Require successful returns from every binding before the random run.
    // The control reuses the same Rust bodies twice. All answers still agree.
    for (name, slot) in SYMBOLS.iter().zip(&HITS) {
        if slot.load(Ordering::Relaxed) == 0 {
            eprintln!("no K return from {name}");
            std::process::exit(1);
        }
        println!("returned {name}");
    }
    let mut seed = 0x9fe2355a1072d494u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut compared = 0;
    for i in 0..1_000_000 {
        let msg = if i % 8 == 0 {
            next() as u32
        } else {
            MESSAGES[next() as usize % MESSAGES.len()]
        };
        let wp = if i % 4 == 0 {
            next()
        } else {
            KEYS[next() as usize % KEYS.len()]
        };
        let lp = next() as u32;
        let flags = next() as u32 & 511;
        let expect = invoke(stock::callback, msg, wp, lp, flags, &tx, &rx);
        let got = invoke(cb, msg, wp, lp, flags, &tx, &rx);
        assert_eq!(expect, got, "callback {i}: {msg} {wp} {lp} {flags}");
        compare_times(f64::from_bits(next()), f64::from_bits(next()));
        compared += 1;
    }
    println!("compared {compared}");
}
