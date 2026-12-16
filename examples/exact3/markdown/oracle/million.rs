// Compare typed APIs in process to keep the generated stream bounded in memory.
include!("grammar.rs");
mod raw {
    include!(concat!(env!("D"), "/k/md.rs"));
}
const COMMANDS: [&str; 18] = [
    "bold",
    "italic",
    "code",
    "strike",
    "link",
    "heading",
    "bullet",
    "ordered",
    "task",
    "quote",
    "codeblock",
    "footnote",
    "figure",
    "indent",
    "outdent",
    "toggleTask",
    "newline",
    "unknown",
];
fn check(i: usize, s: &str, x: u32, y: u32, seed: u32, cfg: &str, bytes: &[u8], w: &mut [u32]) {
    let r = stock::Range::new(x, y);
    let p = port::Range::new(x, y);
    macro_rules! same {
        ($a:expr,$b:expr) => {
            assert_eq!(
                format!("{:?}", $a),
                format!("{:?}", $b),
                "{}",
                stringify!($a)
            )
        };
    }
    same!(r, p);
    same!(stock::Range::caret(x), port::Range::caret(x));
    let a = stock::Atoms::parse(cfg, cfg);
    let b = port::Atoms::parse(cfg, cfg);
    same!(a, b);
    same!(a.spoken(), b.spoken());
    assert_eq!(a.is_empty(), b.is_empty());
    let key = if i % 2 == 0 { "@q" } else { s };
    same!(a.face(key), b.face(key));
    let reveal = i % 3 == 0;
    let u = stock::style(s, reveal.then_some(r));
    let v = port::style(s, reveal.then_some(p));
    same!(u, v);
    same!(
        stock::style_with(s, Some(r), &a),
        port::style_with(s, Some(p), &b)
    );
    assert_eq!(stock::wire::styled(&u), port::wire::styled(&v));
    assert_eq!(
        stock::wire::style(s, Some(r)),
        port::wire::style(s, Some(p))
    );
    assert_eq!(stock::plain(s), port::plain(s));
    assert_eq!(stock::plain_with(s, &a), port::plain_with(s, &b));
    assert_eq!(stock::plain_range(s, r, &a), port::plain_range(s, p, &b));
    same!(stock::embed(s), port::embed(s));
    assert_eq!(stock::video(s), port::video(s));
    let n = i % 21;
    same!(stock::segments(s, n), port::segments(s, n));
    same!(
        stock::segments_with_fences(s, n),
        port::segments_with_fences(s, n)
    );
    macro_rules! pieces {
        ($a:expr,$b:expr) => {{
            let (q, t) = ($a, $b);
            same!(q, t);
            for (left, right) in q.iter().zip(&t) {
                assert_eq!(left.scale.to_bits(), right.scale.to_bits());
                assert_eq!(left.indent.to_bits(), right.indent.to_bits());
            }
            (q, t)
        }};
    }
    pieces!(stock::pieces(s), port::pieces(s));
    let (mut q, mut t) = pieces!(stock::pieces_with(s, &a), port::pieces_with(s, &b));
    assert_eq!(stock::spoken(&q), port::spoken(&t));
    let bits = [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc0ab01, 1, seed];
    for (j, (left, right)) in q.iter_mut().zip(&mut t).enumerate() {
        left.scale = f32::from_bits(bits[(i + j) % bits.len()]);
        left.indent = f32::from_bits(bits[(i + j + 1) % bits.len()]);
        right.scale = left.scale;
        right.indent = left.indent;
    }
    assert_eq!(stock::spoken(&q), port::spoken(&t));
    same!(stock::reply_runs(s), port::reply_runs(s));
    same!(stock::selection(s, r), port::selection(s, p));
    assert_eq!(stock::wire::selection(s, r), port::wire::selection(s, p));
    assert_eq!(
        stock::wire::selection_with(s, r, &a),
        port::wire::selection_with(s, p, &b)
    );
    let name = COMMANDS[seed as usize % COMMANDS.len()];
    let arg = if name == "heading" {
        (i % 10).to_string()
    } else {
        s.to_string()
    };
    let c = stock::wire::command(name, &arg);
    let d = port::wire::command(name, &arg);
    same!(c, d);
    assert_eq!(
        stock::wire::edit(s, r, name, &arg),
        port::wire::edit(s, p, name, &arg)
    );
    let e = stock::edit(s, r, c.unwrap_or(stock::Command::Heading(i as u8)));
    let f = port::edit(s, p, d.unwrap_or(port::Command::Heading(i as u8)));
    same!(e, f);
    assert_eq!(e.apply(s), f.apply(s));
    let (mut l, mut h) = (String::new(), String::new());
    stock::wire::json_string(&mut l, s);
    port::wire::json_string(&mut h, s);
    assert_eq!(l, h);
    let k = i % 4;
    assert_eq!(
        [
            stock::Provider::YouTube,
            stock::Provider::X,
            stock::Provider::Instagram,
            stock::Provider::TikTok
        ][k]
            .name(),
        [
            port::Provider::YouTube,
            port::Provider::X,
            port::Provider::Instagram,
            port::Provider::TikTok
        ][k]
            .name()
    );
    let valid = std::str::from_utf8(bytes);
    assert_eq!(
        raw::md_video(bytes).unwrap(),
        valid.map_or(2, |s| stock::video(s) as u32)
    );
    let tag = i as u8 as u32;
    let op = if tag > 42 { tag } else { 0 };
    let status = raw::md_request(op, 0, 0, bytes, &[], &[], &[], 0, w).unwrap();
    assert_eq!(
        status,
        if valid.is_err() {
            2
        } else if op > 42 {
            3
        } else {
            0
        }
    );
}
fn batch(lane: usize, total: usize) -> usize {
    let mut state = 20261215u32.wrapping_add(lane as u32);
    let mut number = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let mut w = vec![0; 32768];
    let mut checked = 0;
    for i in (lane..total).step_by(4) {
        let mut s = document(i, &mut number);
        match i % 101 {
            0 => s.clear(),
            1 => s.push(char::from((i / 101 % 32) as u8)),
            2 => s.push_str("@q"),
            3 => {
                s = format!(
                    "http://youtu.be/{i:x}{}",
                    ["(", ")", "<[^a]", ".mp4"][number() % 4]
                )
            }
            4 => s = format!("[{}]({})", s, "(".repeat(i % 35) + &")".repeat(i % 35)),
            5 if i % 997 == 0 => s = "a".repeat(2047 + i % 3),
            6 => s = format!("{}{}", ">".repeat(254 + i % 3), s),
            _ if i % 3 == 0 => s.push_str(&format!("{i:x}")),
            _ => {}
        }
        let n = s.encode_utf16().count() + 1;
        let (a, b) = (number() % n, number() % n);
        let (x, y) = (a.min(b) as u32, a.max(b) as u32);
        let seed = number() as u32;
        let sign = ["0", "+", "-", "d"][number() % 4];
        let mut cfg = format!(
            r#"[{{"name":"m","source":"@q","prefix":"@","label":"\u{sign}{:03x}"}}]"#,
            number() % 4096
        );
        if i % 9 == 0 {
            cfg.truncate(number() % cfg.len());
        }
        let mut bytes = (number() as u32).to_le_bytes();
        bytes[0] = i as u8;
        let bytes = &bytes[..1 + number() % 4];
        if let Err(err) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            check(i, &s, x, y, seed, &cfg, bytes, &mut w)
        })) {
            eprintln!("generated index={i} text={s:?} range={x}..{y} seed={seed} config={cfg:?} bytes={bytes:?}");
            std::panic::resume_unwind(err)
        }
        checked += 1;
    }
    checked
}
fn main() {
    let total = 1_000_000;
    let handles: Vec<_> = (0..4)
        .map(|lane| std::thread::spawn(move || batch(lane, total)))
        .collect();
    let checked: usize = handles.into_iter().map(|t| t.join().unwrap()).sum();
    assert_eq!(checked, total);
    println!("matched {checked} generated inputs per typed entry and raw UTF-8 pair");
}
