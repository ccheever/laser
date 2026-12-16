use exact_linux::Held;

fn main() {
    keyboard();
    remote();
    fonts();
    raster();
    session();
    painted();
    atlas();
    boundaries();
    inputs();
    replies();
    refusals();
    review_cases();
    // Covers both sides of each modifier and every code used by typing and pointer.
    let mut state = 0x1eaf1234u32;
    for code in (0..=160)
        .chain([255, 256, u32::MAX])
        .chain((0..32).map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            state
        }))
    {
        println!("bit {code} {}", Held::bit(code).unwrap_or(0));
    }
    // Last, so the rows above keep their numbers.
    focusing();
}
fn hex(s: &str) -> String {
    let mut value = String::from("x");
    for b in s.as_bytes() {
        value.push_str(&format!("{b:02x}"));
    }
    value
}

fn keyboard() {
    use exact_linux::{keymap, keys::chord_matches, Direction::*, Key};
    for bits in 0..=255 {
        let h = Held::of(bits);
        let m = h.shift as u32 + 2 * h.control as u32 + 4 * h.alt as u32 + 8 * h.meta as u32;
        println!("held {bits} {m} {}", h.types());
    }
    for code in (0..=160).chain([u32::MAX]) {
        for shift in [false, true] {
            let (place, key) = keymap::key(code, shift).unwrap_or_default();
            println!(
                "key {code} {} {} {}",
                1 + u32::from(shift),
                hex(place),
                hex(key)
            );
        }
    }
    for (tag, k) in [
        Key::Arrow(Up),
        Key::Arrow(Down),
        Key::Arrow(Left),
        Key::Arrow(Right),
        Key::Ok,
        Key::Back,
        Key::Named("x"),
    ]
    .into_iter()
    .enumerate()
    {
        println!("name {tag} {}", hex(k.name().unwrap_or_default()));
    }
    let test = |s: &str, n: &str, m: u8| {
        let h = Held {
            shift: m & 1 != 0,
            control: m & 2 != 0,
            alt: m & 4 != 0,
            meta: m & 8 != 0,
        };
        println!("chord {} {} {m} {}", hex(s), hex(n), chord_matches(s, n, h));
    };
    for (s, n, m) in [
        ("Meta++", "+", 8),
        ("Control+Plus", "+", 2),
        ("Shift+ArrowDown", "ArrowDown", 1),
        ("Alt+K", "k", 4),
        ("Plus", "+", 0),
        ("+", "+", 0),
        ("Space", " ", 0),
        ("Hyper+K", "k", 0),
        ("Volume", "Volume", 0),
        ("B", "b", 0),
        ("", "", 0),
        ("++", "+", 0),
        ("Shift+", "", 1),
        ("Shift+Shift+X", "x", 1),
        ("Alt+Meta+Shift+Control+x", "X", 15),
        ("Control+++", "+", 2),
        ("F01", "F01", 0),
        ("F0", "F0", 0),
        ("F9", "f9", 0),
        ("F10", "f10", 0),
        ("F13", "F13", 0),
        ("F24", "F24", 0),
        ("F35", "F35", 0),
        ("F36", "F36", 0),
        ("F99", "F99", 0),
        ("F:", "F:", 0),
        ("F3/", "F3/", 0),
        ("F3:", "F3:", 0),
        ("F100", "F100", 0),
        ("é", "É", 0),
        ("İ", "i\u{307}", 0),
        ("Σ", "σ", 0),
        ("🪶", "🪶", 0),
        ("a", "a longer than expected name", 0),
        ("1", "2", 0),
    ] {
        test(s, n, m)
    }
    for key in [
        "F1",
        "F2",
        "F8",
        "F11",
        "F19",
        "F20",
        "F29",
        "F30",
        "F34",
        "F90",
        "F00",
        "F0x",
        "FA",
        "F2a",
        "F",
        "F000",
        "FÆ",
        "F/",
        "F/1",
        "F:0",
        "E1",
        "G1",
        "a+b",
        "Shift++",
        "PluX",
        "Spare",
        "Tob",
        "Enterr",
        "Arrowleft",
        "ShifT+x",
        "Shift",
        "AlT+q",
    ] {
        test(key, key, 0);
    }
    for m in 0..16 {
        test("Control+V", "v", m)
    }
    for n in [
        "Enter",
        "Tab",
        "Escape",
        "Backspace",
        "Delete",
        "Insert",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "Home",
        "End",
        "PageUp",
        "PageDown",
    ] {
        test(n, n, 0)
    }
}

fn remote() {
    use exact_linux::{remote::nearest, Direction::*, Rect};
    let mut seed = 1234567u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 26) as i32
    };
    let start = Rect {
        x: 0,
        y: 0,
        w: 100,
        h: 40,
    };
    let placed = [
        (1, Rect { x: 300, ..start }),
        (
            2,
            Rect {
                x: 160,
                y: 60,
                ..start
            },
        ),
        (3, Rect { y: 180, ..start }),
    ];
    for d in [Up, Down, Left, Right] {
        let emit = |s: Rect, v: &[(u32, Rect)]| {
            let hit = nearest(d, s, v.iter().copied()).map_or(0, |n| 4294967296 + u64::from(n));
            print!("remote {} {hit} {} {} {} {}", d as u32, s.x, s.y, s.w, s.h);
            for (id, r) in v {
                print!(" {} {} {} {} {}", *id as i32, r.x, r.y, r.w, r.h)
            }
            println!();
        };
        emit(start, &[]);
        emit(
            Rect::default(),
            &[(
                7,
                Rect {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 1,
                },
            )],
        );
        emit(
            Rect {
                x: 0,
                y: 0,
                w: 2,
                h: 2,
            },
            &[
                (
                    1,
                    Rect {
                        x: 2,
                        y: 2,
                        w: 2,
                        h: 1,
                    },
                ),
                (
                    2,
                    Rect {
                        x: 0,
                        y: 3,
                        w: 2,
                        h: 1,
                    },
                ),
            ],
        );
        emit(start, &placed);
        emit(start, &[(u32::MAX, placed[0].1), (0, placed[0].1)]);
        let unit = Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        };
        for (x, y, w, h) in [
            (2, 2, 0, 0),
            (2, 1, 0, 2),
            (1, 2, 2, 0),
            (1, 1, 1, 1),
            (0, 0, 2, 2),
            (0, 0, 3, 3),
            (-1, -1, 1, 1),
            (2, 2, 1, 1),
        ] {
            emit(unit, &[(1, Rect { x, y, w, h })]);
        }
        for offset in [0, 1, 2, 3, 4, 6] {
            let straight = Rect {
                x: 0,
                y: 2 + offset,
                w: 2,
                h: 2,
            };
            for side in [-2, -1, 1, 2, 3] {
                let other = Rect {
                    x: side,
                    y: 2,
                    w: 2,
                    h: 2,
                };
                emit(unit, &[(1, other), (2, straight)]);
            }
            emit(
                unit,
                &[
                    (
                        1,
                        Rect {
                            x: 0,
                            y: 2,
                            w: 1,
                            h: 3,
                        },
                    ),
                    (
                        2,
                        Rect {
                            x: 0,
                            y: 2 + offset,
                            w: 1,
                            h: 3,
                        },
                    ),
                ],
            );
        }
        for _ in 0..48 {
            let mut item = || Rect {
                x: draw() - 32,
                y: draw() - 32,
                w: draw() / 3,
                h: draw() / 3,
            };
            emit(
                item(),
                &[(0, item()), (1, item()), (u32::MAX, item()), (5, item())],
            );
        }
    }
}
fn fonts() {
    use exact_linux::font::*;
    use exact_scene::text::WhiteSpace::*;
    for n in [
        0.0,
        0.49,
        0.5,
        1.0,
        15.5,
        16.0,
        23.99,
        24.0,
        32.0,
        -1.0,
        4294967296.0,
        f32::MAX,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        println!("scale {} {} {}", n.to_bits(), pixels(n), scale(n));
    }
    for c in (0..=128).chain([0x10ffff]) {
        let (a, rows) = glyph(char::from_u32(c).unwrap());
        print!("glyph {c} {a}");
        for x in rows {
            print!(" {x}")
        }
        println!();
    }
    for s in [
        "",
        "a",
        "  a\t \nxyz  ",
        "a  b\n",
        "  ",
        "aa bb c",
        "Café  🪶",
        "\na\n\n",
        "X\u{a0} \tY",
        " \r\x0b\x0c  ",
        "Enter",
        "Hi",
        "Address",
    ] {
        println!("width {} {}", hex(s), width(s));
        for (mode, ws) in [Normal, Nowrap, Pre, PreWrap, PreLine]
            .into_iter()
            .enumerate()
        {
            for limit in [None, Some(0), Some(width(s)), Some(12)] {
                let lines = wrap(s, limit, ws);
                println!(
                    "wrap {} {} {mode} {}",
                    hex(s),
                    limit.unwrap_or(u32::MAX),
                    hex(&(lines.join("\n") + "\n"))
                );
            }
        }
    }
}
fn raster() {
    use exact_linux::{
        frame::{faded, inner, opaque, Clip, SQUARE},
        Frame, Picture, Rect,
    };
    let rect = |r: Rect| [r.x, r.y, r.w, r.h];
    for c in [0, 0x12345678, 0x123456ff, 0xf1cc7711, u32::MAX] {
        for a in [0, 1, 127, 254, 255] {
            println!("colour {c} {a} {} {}", opaque(c), faded(c, a));
        }
    }
    for v in [-1.5f32, -0.5, 0.0, 0.49, 0.5, 1.5, 32.0] {
        let r = Rect::snap(v, -v, 1.5, 3.25);
        println!("snap {} {} {} {} {}", v.to_bits(), r.x, r.y, r.w, r.h);
    }
    let mut seed = 179u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 28) as i32
    };
    for i in 0..40 {
        let mut frame = Frame::new(10, 10, 0xffff_ffff);
        let bounds = frame.bounds();
        let mut r = Rect {
            x: rand() - 8,
            y: rand() - 8,
            w: rand(),
            h: rand(),
        };
        let mut radii = std::array::from_fn(|_| (rand() - 2, rand() - 2));
        let mut widths = std::array::from_fn(|_| rand() % 4);
        let mut clip = Clip::to(bounds);
        if i % 2 == 0 {
            clip.round = Some((bounds, [(4, 4); 4]));
        }
        if i < 3 {
            r = Rect {
                x: 4,
                y: 1,
                w: 1,
                h: 8,
            };
            radii = SQUARE;
            widths = [0; 4];
            widths[[3, 1, 2][i]] = 1;
            if i == 2 {
                r = Rect {
                    x: 1,
                    y: 5,
                    w: 8,
                    h: 1,
                };
            }
        }
        if i == 3 {
            r = bounds;
            radii = [(999999, 999999); 4];
        }
        if i == 4 {
            r = bounds;
            radii = SQUARE;
        }
        let mut params = rect(r).to_vec();
        for (x, y) in radii {
            params.extend([x, y]);
        }
        params.extend(widths);
        params.extend(rect(clip.rect));
        params.push(clip.round.is_some() as i32);
        params.extend(rect(bounds));
        params.extend([4; 8]);
        let (ins, cs) = inner(r, radii, widths);
        let mut dims = rect(ins).to_vec();
        for (x, y) in cs {
            dims.extend([x, y]);
        }
        let codes = |v: &[i32]| v.iter().map(|x| format!("{:08x}", x)).collect::<String>();
        println!("inner {} {}", codes(&params), codes(&dims));
        let cols = [0x112233ff, 0xff0000ff, 0x0000ffff, 0x000000ff];
        let op = if i < 3 {
            1
        } else if i == 3 {
            0
        } else {
            i % 6
        };
        match op {
            0 => frame.fill(r, radii, clip, cols[0]),
            1 => frame.border(r, radii, widths, cols, clip),
            2 => frame.invert(r, radii, clip),
            3 | 4 => frame.picture(
                &Picture {
                    width: if op == 3 { u32::MAX } else { 2 },
                    height: 2,
                    pixels: vec![0x01020300, 0xff0080c0, 0x112233ff, 0x0000ff80],
                },
                r,
                clip,
            ),
            _ => frame.text("Aé", r.x, r.y, 1, clip, 0x221177bf),
        }
        println!(
            "draw {op} {} {}",
            codes(&params),
            codes(&frame.pixels.iter().map(|x| *x as i32).collect::<Vec<_>>())
        );
    }
    let frame = Frame {
        width: 2,
        height: 1,
        pixels: vec![0xff001122, 0xff778899],
    };
    for scale in [0, 1, 2, 3] {
        let f = frame.scaled(scale);
        println!(
            "ppm {scale} {} {} x{}",
            f.width,
            f.height,
            f.ppm()
                .iter()
                .map(|p| format!("{p:02x}"))
                .collect::<String>()
        );
    }
}

// Stage and abandon one frame, retry, then move and clear focus before
// resizing. Capture only host observations, independent of scene layout.
fn session() {
    use exact_linux::Host;
    let plan = contract::compile("component App\n  view\n    text \"Page\"\n").unwrap();
    let mut host = Host::boot(plan, "/", (), (), (256, 144)).unwrap();
    print!("session");
    for op in 0..7 {
        match op {
            1 => drop(host.stage()),
            2 | 5 => {
                host.frame().unwrap();
            }
            3 => host.set_focus(Some(0)),
            4 => host.set_focus(None),
            6 => host.resize((300, 200)).unwrap(),
            _ => {}
        }
        let (w, h) = host.size();
        print!(
            " {} {} {} {}",
            w,
            h,
            host.stale(),
            host.focus().map_or(0, |n| (1u64 << 32) + n as u64)
        );
    }
    println!();
}

// Whole rendered frames, hashed: headings, wrapped and aligned paragraphs,
// a large font, fields with a value, a placeholder and a password, and a
// button whose label joins nested text. The K-backed tree must print the
// same rows, so every paint and measurement output reaches a comparison.
fn painted() {
    use exact_linux::{Host, Keys};
    const PAGE: &str = r#"component App
  state name = "Ada"
  state pass = "hunter2"
  action rename(v: string)
    name = v
  action keep(v: string)
    pass = v
  view
    column gap=3 padding=5
      text "Details" role="heading" aria-level=2
      text "A paragraph long enough to wrap over several lines of a small display." testId="para"
      text "Centred" text-align="center" width="100%"
      text "Right" text-align="end" width="100%"
      text "Big" font-size=32
      input value=name input=rename aria-label="Name" testId="name"
      input placeholder="Nothing yet" aria-label="Empty" testId="empty"
      input type="password" value=pass input=keep aria-label="Pass" testId="pass"
      button press=rename("x") testId="go":
        text "Go "
        text "now"
"#;
    let fnv = |pixels: &[u32]| {
        pixels.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, p| {
            (h ^ u64::from(*p)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let plan = contract::compile(PAGE).unwrap_or_else(|e| panic!("{e:?}"));
    let mut host = Host::boot(plan, "/", (), (), (200, 260)).unwrap();
    host.keys_are(Keys::Keyboard);
    for step in 0..4 {
        match step {
            1 => host.set_focus(host.find("name")),
            2 => {
                host.key_down(30, false).unwrap();
                host.key_up(30);
            }
            3 => {
                host.set_focus(host.find("pass"));
                host.key_down(14, false).unwrap();
                host.key_up(14);
            }
            _ => {}
        }
        let frame = host.frame().unwrap();
        println!(
            "painted {step} {} {} {:016x}",
            frame.width,
            frame.height,
            fnv(&frame.pixels)
        );
    }
}

fn atlas() {
    let font = include_str!("../fonts/born2bsportyv2-16.bdf");
    print!("atlas {} x", hex(font));
    for c in ' '..='~' {
        let (width, rows) = exact_linux::font::glyph(c);
        print!("{width:02x}");
        for row in rows {
            for b in row.to_le_bytes() {
                print!("{b:02x}");
            }
        }
    }
    println!();
}

fn boundaries() {
    use exact_linux::{Host, Rect};
    for w in [-1, 0, 1, 2, 8] {
        for h in [-1, 0, 1, 2, 8] {
            let r = Rect { x: 1, y: 2, w, h };
            for (x, y) in [(0, 1), (1, 2), (2, 3), (1 + w, 2 + h), (w, 1 + h)] {
                println!(
                    "contains {w} {h} {x} {y} {} {}",
                    r.is_empty(),
                    r.contains(x, y)
                );
            }
        }
    }
    for n in [0, 25, 50, 100] {
        let plan=contract::compile(&format!("component App\n  view\n    progress value=\"{n}\" max=\"100\" width=40 height=10 aria-label=\"Load\"\n")).unwrap();
        let mut host = Host::boot(plan, "/", (), (), (40, 10)).unwrap();
        let frame = host.frame().unwrap();
        let count = (2..38)
            .filter(|&x| frame.pixel(x, 4) == Some(0xff000000))
            .count();
        println!("progress 36 {} {count}", n * 10000);
    }
}

fn inputs() {
    use exact_linux::Host;
    let plan=contract::compile("component App\n  view\n    input aria-label=\"Field\" testId=\"field\" width=40 height=20\n").unwrap();
    let mut host = Host::boot(plan, "/", (), (), (64, 32)).unwrap();
    host.frame().unwrap();
    let id = host.find("field").unwrap();
    for (x, y) in [
        (0.0, 0.0),
        (39.9, 19.99),
        (40., 1.),
        (1., 20.),
        (-0.1, 3.),
        (0., -0.1),
    ] {
        let rows = host
            .presented()
            .unwrap()
            .controls
            .iter()
            .flat_map(|c| {
                let (r, s) = (c.rect, c.clip);
                [c.node as i32, r.x, r.y, r.w, r.h, s.x, s.y, s.w, s.h]
            })
            .collect::<Vec<_>>();
        host.pointer_down(x, y).unwrap();
        print!(
            "hit {} {} {}",
            x.to_bits(),
            y.to_bits(),
            host.focus().map_or(0, |n| 4294967296 + n as u64)
        );
        for n in rows {
            print!(" {n}");
        }
        println!();
        host.pointer_leave();
    }
    host.set_focus(Some(id));
    for key in [
        "Backspace",
        "H",
        "é",
        "🪶",
        "Backspace",
        "K",
        "Delete",
        " ",
        "a",
        "\u{301}",
        "Backspace",
    ] {
        let before = hex(host.field_text(id));
        host.stroke(key, Held::default(), false).unwrap();
        host.frame().unwrap();
        println!("edit {before} {} {}", hex(key), hex(host.field_text(id)));
    }
}

fn replies() {
    use exact_plan::Value;
    for value in [
        Value::Number(-0.0),
        Value::Number(1.5),
        Value::Number(f64::from_bits(0x7ff8_0000_0000_0001)),
        Value::Bool(false),
        Value::Bool(true),
        Value::str(""),
        Value::str("é\0"),
        Value::str("from the worker thread"),
        Value::Unit,
        Value::Option(None),
        Value::some(Value::Unit),
        Value::list(vec![]),
        Value::record(vec![]),
        Value::list(vec![Value::Unit, Value::Unit]),
        Value::record(vec![Value::Unit]),
    ] {
        use exact_plan::Value::*;
        let (kind, payload) = match &value {
            Number(v) => (0, v.to_bits()),
            Bool(v) => (1, u64::from(*v)),
            HeapStr(_) => (2, 0),
            InlineStr(_) => (3, 0),
            Unit => (4, 0),
            Option(v) => (5, u64::from(v.is_some())),
            List(v) => (6, v.len() as u64),
            Record(v) => (7, v.len() as u64),
        };
        let bytes = value
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        println!(
            "reply {kind} {payload} {} x{bytes}",
            hex(value.as_str().unwrap_or_default())
        );
    }
}

// In the pinned dev profile intermediate integer overflow panics.
// Compare that outcome separately from misses, clamping and empty output.
fn refusals() {
    use exact_linux::{frame::faded, Frame, Rect};
    use std::panic::{catch_unwind, set_hook, take_hook};
    let hook = take_hook();
    set_hook(Box::new(|_| {}));
    let hole = Frame {
        width: 1,
        height: 1,
        pixels: vec![],
    };
    let wide = Frame {
        width: u32::MAX,
        height: 0,
        pixels: vec![],
    };
    let edge = Rect {
        x: i32::MAX,
        y: i32::MAX,
        w: 1,
        h: 1,
    };
    let flat = Rect { x: 0, w: 1, ..edge };
    let short = |id| {
        use exact_linux::frame::{Clip, SQUARE};
        let mut frame = Frame {
            width: 2,
            height: 1,
            pixels: vec![0],
        };
        let bounds = frame.bounds();
        let clip = Clip::to(Rect {
            w: if id == 21 { 1 } else { 2 },
            ..bounds
        });
        match id {
            16 | 17 => frame.fill(bounds, SQUARE, clip, if id == 16 { 0 } else { 255 }),
            18 | 21 => frame.invert(bounds, SQUARE, clip),
            _ => frame.picture(
                &exact_linux::Picture {
                    width: 1,
                    height: 1,
                    pixels: vec![if id == 19 { 0 } else { 255 }],
                },
                bounds,
                clip,
            ),
        }
    };
    let cases = [
        catch_unwind(|| hole.pixel(0, 0)).is_err(),
        catch_unwind(|| hole.pixel(1, 0)).is_err(),
        catch_unwind(|| hole.scaled(65536)).is_err(),
        catch_unwind(|| hole.scaled(65535)).is_err(),
        catch_unwind(|| wide.scaled(2)).is_err(),
        catch_unwind(|| wide.scaled(1)).is_err(),
        catch_unwind(|| edge.contains(i32::MAX, 0)).is_err(),
        catch_unwind(|| edge.contains(0, 0)).is_err(),
        catch_unwind(|| flat.contains(0, i32::MAX)).is_err(),
        catch_unwind(|| flat.contains(1, i32::MAX)).is_err(),
        catch_unwind(|| edge.inset([0, 0, 0, 1])).is_err(),
        catch_unwind(|| edge.intersect(edge)).is_err(),
        catch_unwind(|| faded(255, 0x01010101)).is_err(),
        catch_unwind(|| faded(255, 0x01010102)).is_err(),
        catch_unwind(|| Frame::new(65536, 65536, 0)).is_err(),
        catch_unwind(|| Rect::snap(-2147483648., 0., 4294967296., 1.)).is_err(),
        catch_unwind(|| short(16)).is_err(),
        catch_unwind(|| short(17)).is_err(),
        catch_unwind(|| short(18)).is_err(),
        catch_unwind(|| short(19)).is_err(),
        catch_unwind(|| short(20)).is_err(),
        catch_unwind(|| short(21)).is_err(),
    ];
    set_hook(hook);
    for (i, refused) in cases.into_iter().enumerate() {
        println!("guard {i} {refused}");
    }
}

// The public frame permits empty shapes and short backing storage. Run
// against both trees so the vector includes refusal as well as pixels.
fn review_cases() {
    use exact_linux::{
        frame::{inner, Clip, SQUARE},
        remote::nearest,
        Direction, Frame, Picture, Rect,
    };
    use std::panic::{catch_unwind, set_hook, take_hook};
    let hook = take_hook();
    set_hook(Box::new(|_| {}));
    for id in 0..=68 {
        let result = catch_unwind(|| {
            let mut f = Frame::new(16, 12, 0x10203040);
            let mut r = Rect {
                x: 4,
                y: 4,
                w: 6,
                h: 3,
            };
            let mut clip = Clip::to(f.bounds());
            let mut widths = [1; 4];
            let mut radii = SQUARE;
            match id {
                0 | 1 => r.h = -3,
                2 | 3 => r.w = -3,
                4..=8 => {
                    clip.round = Some((Rect { w: -3, ..r }, SQUARE));
                    if id != 8 {
                        r.h = 0;
                    }
                }
                9..=10 => {
                    r = Rect {
                        x: 0,
                        y: 0,
                        w: 10,
                        h: 10,
                    };
                    if id == 9 {
                        widths = [i32::MAX; 4]
                    } else {
                        widths = [i32::MIN, 0, 0, 0];
                        radii = [(3, 3); 4];
                    }
                    inner(r, radii, widths);
                    return 0;
                }
                11..=13 => {
                    let edge = Rect {
                        x: i32::MAX,
                        y: i32::MAX,
                        w: 1,
                        h: 1,
                    };
                    let one = Rect {
                        x: 0,
                        y: 0,
                        w: 1,
                        h: 1,
                    };
                    let v = match id {
                        11 => nearest(Direction::Up, edge, [(1, one)]),
                        12 => nearest(Direction::Up, one, [(1, edge)]),
                        _ => nearest(
                            Direction::Right,
                            one,
                            [
                                (1, Rect { x: 3, y: 1, ..one }),
                                (2, Rect { x: 1, y: 7, ..one }),
                            ],
                        ),
                    };
                    return v.unwrap_or(0);
                }
                14..=18 => r.x = i32::MAX,
                19 => return exact_linux::font::pixels(f32::from_bits(0x4f400000)),
                20 => {
                    f.pixels[0] = 0xff000000;
                    f.fill(f.bounds(), SQUARE, clip, 0x0100007f);
                    return f.pixels[0];
                }
                21 => radii = [(i32::MAX, 1); 4],
                22 => {
                    radii = [(i32::MAX, 1); 4];
                    r.h = 0;
                }
                23 => {
                    r.w = -3;
                    r.h = 0;
                }
                24 => {
                    r.y = i32::MIN;
                    r.h = 0;
                }
                // The right edge overflows on a rectangle with no visible row.
                25 => {
                    r.x = i32::MAX;
                    r.y = 100;
                }
                // A corner whose radii multiply to the largest product
                // the squared ellipse test fits in i64, and one past it.
                26 | 27 => {
                    r = Rect {
                        x: 0,
                        y: -1518,
                        w: 1_000_000,
                        h: 3000,
                    };
                    radii[0] = (if id == 26 { 999_671 } else { 999_672 }, 1519);
                }
                // The inset fits, but the bottom edge passes i32 on row 1.
                28 => widths = [1, 1, -2_147_483_645, 1],
                29 => r.x = 100,
                // Round clips over the whole frame whose corner cut runs
                // on a row outside the shape's own rect, or at an i64
                // limit of the ellipse test. 30/31: ry = 0, where Rust's
                // 4*rx*rx overflows before the factor ry (audit B2).
                30..=33 | 52..=55 => {
                    let (shape, corner) = match id {
                        30 | 31 => (
                            Rect { x: 0, y: 1, w: 1_518_500_250, h: 1 },
                            (if id == 30 { 1_518_500_250 } else { 1_518_500_249 }, 0),
                        ),
                        // rx*ry = 1,518,500,250 with the left side fitting:
                        // only the right side 4*rx*rx*ry*ry overflows.
                        32 => (
                            Rect { x: 0, y: -1241, w: 2_000_000, h: 3000 },
                            (1_222_625, 1242),
                        ),
                        // A row above the shape cuts all three columns.
                        33 => (Rect { x: 0, y: 1, w: 10, h: 1 }, (3, 0)),
                        // dy = 3,037,000,499 squares inside i64; two more do not.
                        52 | 53 => (
                            Rect { x: 0, y: if id == 52 { 1_518_500_251 } else { 1_518_500_250 }, w: 10, h: 1 },
                            (1, 0),
                        ),
                        // dx*dx + dy*dy fits, then passes i64 by two rows.
                        _ => (
                            Rect { x: 0, y: if id == 54 { 433_821_123 } else { 433_821_122 }, w: 10, h: 1_000_000_000 },
                            (1, 1_000_000_000),
                        ),
                    };
                    let mut round = SQUARE;
                    round[0] = corner;
                    clip.round = Some((shape, round));
                    r = f.bounds();
                }
                // Each inset subtraction on either side of i32.
                34..=41 => {
                    r = Rect { x: 0, y: 0, w: 10, h: 10 };
                    let edge = [2, 3, 0, 1][(id as usize - 34) / 2];
                    widths = [0; 4];
                    widths[edge] = if id % 2 == 0 { -2_147_483_647 } else { -2_147_483_637 };
                    // 38..=41: the first subtraction overflows and the
                    // second, by the opposite width, would bring it back.
                    if id >= 38 {
                        widths[edge ^ 2] = 100;
                    }
                    inner(r, SQUARE, widths);
                    return 0;
                }
                // Each of the four radius sums fitted() takes, past i32
                // and at i32::MAX; 50/51 through inner.
                42..=51 => {
                    let side = if id >= 50 { 0 } else { (id as usize - 42) / 2 };
                    let big = if id % 2 == 0 { i32::MAX } else { i32::MAX - 1 };
                    match side {
                        0 => radii = [(big, 0), (1, 0), (0, 0), (0, 0)],
                        1 => radii = [(0, 0), (0, big), (0, 1), (0, 0)],
                        2 => radii = [(0, 0), (0, 0), (1, 0), (big, 0)],
                        _ => radii = [(0, big), (0, 0), (0, 0), (0, 1)],
                    }
                    if id >= 50 {
                        inner(Rect { x: 0, y: 0, w: 10, h: 10 }, radii, [0; 4]);
                        return 0;
                    }
                }
                // Text at scale u32::MAX: each dot is -1 wide and draws nothing.
                56 => {
                    f.text("A", r.x, r.y, u32::MAX, clip, 255);
                    return u32::try_from(f.pixels.iter().filter(|&&p| p != 0xff102030).count()).unwrap();
                }
                // One corner's radius less its border passes i32 while the
                // inset still fits: top left by its left width, bottom left
                // by its left width, bottom right by its bottom width.
                // 63..=65: radius 4, which still fits.
                57..=59 | 63..=65 => {
                    let k = if id < 60 { 5 } else { 4 };
                    let (radii, widths) = match id {
                        57 | 63 => ([(k, k), (0, 0), (0, 0), (0, 0)], [0, i32::MAX, 0, -2_147_483_643]),
                        58 | 64 => ([(0, 0), (0, 0), (0, 0), (k, k)], [0, i32::MAX, 0, -2_147_483_643]),
                        _ => ([(0, 0), (0, 0), (k, k), (0, 0)], [i32::MAX, 0, -2_147_483_643, 0]),
                    };
                    inner(Rect { x: 0, y: 0, w: 10, h: 10 }, radii, widths);
                    return 0;
                }
                // A round clip whose row offsets pass i32: above on row 0,
                // the shape's last row on row 0, below on row 1.
                // 66..=68: one step back, on only the rows that still fit.
                60..=62 | 66..=68 => {
                    let mut round = SQUARE;
                    let shape = match id {
                        60 => Rect { x: 0, y: i32::MIN, w: 10, h: 100 },
                        61 => Rect { x: 0, y: -2_147_483_643, w: 10, h: -5 },
                        62 => Rect { x: 0, y: 0, w: 10, h: -2_147_483_647 },
                        66 => Rect { x: 0, y: -2_147_483_647, w: 10, h: 1 },
                        67 => Rect { x: 0, y: -2_147_483_642, w: 10, h: -5 },
                        _ => Rect { x: 0, y: 0, w: 10, h: -2_147_483_646 },
                    };
                    if id >= 66 {
                        clip.rect.h = if id == 68 { 2 } else { 1 };
                    }
                    if id != 60 && id != 66 {
                        round[0] = (0, 1);
                        round[1] = (0, 1);
                    }
                    clip.round = Some((shape, round));
                    r = f.bounds();
                }
                _ => unreachable!(),
            }
            match id {
                1 | 3 | 5 | 15 => f.invert(r, radii, clip),
                6 | 16 | 23 | 28 => f.border(r, radii, widths, [255; 4], clip),
                7 | 17 | 29 => f.picture(
                    &Picture {
                        width: 1,
                        height: 1,
                        pixels: vec![255],
                    },
                    r,
                    clip,
                ),
                8 | 18 => f.text("A", r.x, r.y, 1, clip, 255),
                _ => f.fill(r, radii, clip, 255),
            }
            u32::try_from(f.pixels.iter().filter(|&&p| p != 0xff102030).count()).unwrap()
        });
        println!(
            "review {id} {}",
            result.map(u64::from).unwrap_or(1u64 << 32)
        );
    }
    set_hook(hook);
}

// Where the focus came from. A page's focus() keeps the ring as boot left
// it, so a focused button is drawn with its ring. A focus whose node the
// applied revision does not hold is dropped by the next settle, and that
// leaves a presented frame current.
fn focusing() {
    use exact_linux::Host;
    const PAGE: &str = r#"component App
  state name = "Ada"
  action rename(v: string)
    name = v
  view
    button press=rename("x") testId="go":
      text "Go"
"#;
    let plan = contract::compile(PAGE).unwrap_or_else(|e| panic!("{e:?}"));
    let mut host = Host::boot(plan, "/", (), (), (64, 32)).unwrap();
    let plain = host.frame().unwrap().pixels.clone();
    let go = host.find("go").unwrap();
    host.set_focus(Some(go));
    let ringed = host.frame().unwrap().pixels != plain;
    host.set_focus(Some(go + 999));
    host.frame().unwrap();
    host.settle().unwrap();
    println!(
        "focusing {go} {} {} {}",
        ringed as u8,
        host.stale(),
        host.focus().map_or(0, |n| 4294967296 + n as u64)
    );
}
