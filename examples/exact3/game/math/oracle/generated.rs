// Seeded grammar and reader comparisons. Every input is reconstructed from
// the seed and ordinal. Refusals are compared alongside successful results.
use exact_game_data::{Data, DecodeError, Reader};
use exact_game_math::{shader_fns as sh, Pose, Quat, Vec2, Vec3};
use std::panic::{catch_unwind, UnwindSafe};
include!(concat!(env!("O"), "/native/math.rs"));
use ffi as k;

const SEED: u64 = 0x512e_1ce4_5678_91ab;
struct Stream(u64);
impl Stream {
    fn draw(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize
    }
}

fn checked<T>(f: impl FnOnce() -> T + UnwindSafe) -> Result<T, u32> {
    catch_unwind(f).map_err(|error| {
        let msg = error
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| error.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        if msg.contains("has no `_`") {
            2
        } else if msg.contains("carries its type") {
            3
        } else if msg.contains("overflow") || msg.contains("index out of bounds") {
            6
        } else {
            panic!("unclassified Rust refusal {msg}")
        }
    })
}

fn stream(s: &str, step: usize, write: bool, status: u32, expected: &Result<[u8; 128], u32>) {
    let mut state = k::GMStream::default();
    let mut buf = [0; 128];
    let mut pos = 0;
    let mut total = 0;
    loop {
        let end = (pos + step).min(s.len());
        let last = end == s.len();
        let slice = &s.as_bytes()[pos..end + usize::from(!last)];
        let dst = if write {
            &mut buf[total..]
        } else {
            &mut [][..]
        };
        state = k::gm_stream(&state, slice, last, write, dst).unwrap();
        total += state.cursor.used as usize;
        assert_eq!(state.total, total as u64);
        if last || state.cursor.status != 0 {
            break;
        }
        pos = end;
    }
    assert_eq!(state.cursor.status, status);
    if let Ok(want) = expected {
        assert_eq!(total, sh::typed_length(s));
        if write {
            assert_eq!(&buf, want);
        }
    }
}

fn text(s: &str, step: usize) -> u32 {
    let want = checked(|| sh::typed_length(s));
    let bytes = checked(|| sh::typed::<128>(s));
    let len = k::gm_typed_length(s.as_bytes()).unwrap();
    let mut buf = [0xae; 128];
    let got = k::gm_typed(s.as_bytes(), &mut buf).unwrap();
    let status = want.as_ref().err().copied().unwrap_or(0);
    stream(s, step, true, status, &bytes);
    stream(s, step, false, status, &bytes);
    assert_eq!(bytes.as_ref().err().copied().unwrap_or(0), status);
    assert_eq!((len.status, got.status), (status, status));
    assert_eq!((len.size, len.at), (got.size, got.at));
    if let Ok(n) = want {
        assert_eq!((len.size, len.at), (n as u64, s.len() as u32));
        assert_eq!(&buf[..n], &bytes.unwrap()[..n]);
        assert!(buf[n..].iter().all(|&x| x == 0xae));
        if n > 0 {
            let save = buf;
            let short = k::gm_typed(s.as_bytes(), &mut buf[..n - 1]).unwrap();
            assert_eq!((short.status, short.size, short.at), (4, n as u64, 0));
            assert_eq!(save, buf);
        }
    } else {
        assert_eq!(buf, [0xae; 128]);
    }
    status
}

fn parts(strings: &[&str]) {
    let mut pool = Vec::new();
    let mut spans = Vec::new();
    for s in strings.iter().rev() {
        let start = pool.len() as u32;
        pool.extend_from_slice(s.as_bytes());
        spans.extend([pool.len() as u32, start]);
    }
    spans.reverse();
    let n = sh::length(strings);
    let want = sh::joined::<128>(strings);
    let mut assembled = [0; 128];
    let mut total = 0;
    for text in strings.iter().copied().chain([""]) {
        let len = k::gm_part(total, text.as_bytes(), false, &mut []).unwrap();
        let part = k::gm_part(
            total,
            text.as_bytes(),
            true,
            &mut assembled[total as usize..],
        )
        .unwrap();
        assert_eq!(
            (len.status, len.size, len.at),
            (0, total + text.len() as u64, text.len() as u32)
        );
        assert_eq!(
            (part.status, part.size, part.at),
            (len.status, len.size, len.at)
        );
        total = part.size;
    }
    assert_eq!(assembled, want);
    assert_eq!(total, n as u64);
    let len = k::gm_length(&pool, &spans).unwrap();
    let mut buf = [0xa5; 128];
    let joined = k::gm_joined(&pool, &spans, &mut buf[..n]).unwrap();
    assert_eq!(
        (len.status, len.size, len.at),
        (0, n as u64, strings.len() as u32)
    );
    assert_eq!(
        (joined.status, joined.size, joined.at),
        (len.status, len.size, len.at)
    );
    assert_eq!(&buf[..n], &want[..n]);
    assert!(buf[n..].iter().all(|&x| x == 0xa5));
    if n > 0 {
        let save = buf;
        let short = k::gm_joined(&pool, &spans, &mut buf[..n - 1]).unwrap();
        assert_eq!((short.status, short.size, short.at), (4, n as u64, 0));
        assert_eq!(buf, save);
    }
}

fn raw(bytes: &[u8]) -> bool {
    let invalid = std::str::from_utf8(bytes).is_err();
    let mut buf = [0x72; 128];
    let spans = [0, bytes.len() as u32];
    let step = k::gm_part(19, bytes, false, &mut []).unwrap();
    assert_eq!(
        (step.status, step.at),
        (invalid as u32, if invalid { 0 } else { bytes.len() as u32 })
    );
    let len = k::gm_length(bytes, &spans).unwrap();
    let copy = k::gm_shader_text(bytes, &spans, &mut buf).unwrap();
    assert_eq!((len.status, copy.status), (invalid as u32, invalid as u32));
    if invalid {
        assert_eq!(k::gm_typed_length(bytes).unwrap().status, 1);
        assert_eq!(k::gm_typed(bytes, &mut buf).unwrap().status, 1);
        assert_eq!(buf, [0x72; 128]);
    } else {
        assert_eq!(&buf[..bytes.len()], bytes);
    }
    invalid
}

fn decode<T: Data>(bytes: &[u8], kind: u32, fields: impl Fn(T) -> Vec<f32>) -> bool {
    let mut reader = Reader::new(bytes);
    let result = T::decode(&mut reader);
    let mut words = [0xdead_beef; 10];
    let read = k::gm_decode(kind, bytes, &mut words).unwrap();
    assert_eq!(
        (read.at as usize, read.end as usize),
        (reader.position(), bytes.len())
    );
    match result {
        Err(DecodeError::End { at }) => {
            assert_eq!(at, bytes.len());
            assert_eq!(read.status, 1);
            assert_eq!(words, [0xdead_beef; 10]);
            false
        }
        Err(e) => panic!("unexpected reader refusal {e:?}"),
        Ok(v) => {
            assert_eq!(read.status, 0);
            let encoded = exact_game_data::encode(&v);
            let expected = fields(v);
            for (i, x) in expected.iter().enumerate() {
                assert_eq!(words[i], x.to_bits());
            }
            let mut out = [0; 40];
            let write = k::gm_encode(kind, &words, &mut out).unwrap();
            assert_eq!(write.status, 0);
            assert_eq!(&out[..write.at as usize], encoded);
            true
        }
    }
}

// The Rust macro has no K source output. Generate the expected K fragment
// alongside the input and compare literal validity and WGSL with Rust.
fn expand(i: usize, depth: usize) -> bool {
    let open = "(".repeat(depth);
    let close = ")".repeat(depth);
    let suffix = match i % 16 {
        0 => "",
        1 => "_u32",
        _ => "u32",
    };
    let src = format!("fn f(x: u32) -> u32 {{\n return {open}x + {i}{suffix}{close}; }}");
    let rust = checked(|| sh::typed_length(&src));
    let mut stack = vec![0; depth.max(1)];
    let mut buf = vec![0; src.len() + 32];
    let n = k::gm_shader_fns(src.as_bytes(), b"", &mut stack, &mut buf).unwrap() as usize;
    assert_eq!(n > 0, rust.is_ok(), "{src:?}");
    if let Ok(size) = rust {
        let expected = format!("pub fn gm_f(x:u32)->u32:\n\treturn {open}x+as_u32({i}){close}\n");
        assert_eq!(&buf[..n], expected.as_bytes(), "{src:?}");
        let mut wgsl = vec![0; size];
        let typed = k::gm_typed(src.as_bytes(), &mut wgsl).unwrap();
        assert_eq!((typed.status, typed.size), (0, size as u64));
        if depth <= 16 {
            assert_eq!(wgsl, &sh::typed::<128>(&src)[..size]);
        } else {
            assert_eq!(wgsl, &sh::typed::<4096>(&src)[..size]);
            let short =
                k::gm_shader_fns(src.as_bytes(), b"", &mut stack[..depth - 1], &mut buf).unwrap();
            assert_eq!(short, 0);
        }
        true
    } else {
        false
    }
}

fn main() {
    let tokens = [
        "",
        " ",
        "\n",
        "\r\n",
        "\0",
        "\u{1f}",
        "\u{7f}",
        "é",
        "🦀",
        "x",
        "X",
        "0",
        "9",
        "u",
        "i",
        "f",
        "3",
        "2",
        "32",
        "u32",
        "i32",
        "f32",
        "e",
        "E",
        "+",
        "-",
        ".",
        "_",
        "(",
        ")",
        "{",
        "}",
        ",",
        "0x",
        "0X",
        "1e",
        "1.0e-3f32",
        "0xffu32",
        " 2i32",
        "3_0u32",
        "((x))",
        "(\na\n)",
    ];
    let mut rand = Stream(SEED);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut status = [0u64; 7];
    let mut success = [0u64; 4];
    let mut invalid = 0;
    let mut rows = 0;
    let mut expanded = 0u64;
    for i in 0..1_000_000 {
        let mut pieces = Vec::new();
        let wide = "x".repeat(128);
        if i % 4096 == 0 {
            pieces.push(wide.as_str())
        } else {
            for _ in 0..rand.draw() % 15 {
                pieces.push(tokens[rand.draw() % tokens.len()]);
            }
        }
        let input = pieces.concat();
        let mut data = [0u8; 48];
        for b in &mut data {
            *b = rand.draw() as u8;
        }
        data[0] = i as u8;
        let n = rand.draw() % 49;
        let probe = 1 + rand.draw() % 47;
        let row = catch_unwind(|| {
            let depth = if i % 4096 == 2 {
                1024
            } else {
                data[1] as usize % 17
            };
            let expanded = expand(i, depth);
            let code = text(&input, 1 + i % 17);
            parts(&pieces);
            let bad = raw(&data[..probe]);
            let b = &data[..n];
            let passes = [
                decode::<Vec2>(b, 2, |v| vec![v.x, v.y]),
                decode::<Vec3>(b, 3, |v| vec![v.x, v.y, v.z]),
                decode::<Quat>(b, 4, |v| vec![v.x, v.y, v.z, v.w]),
                decode::<Pose>(b, 10, |p| {
                    let (t, q, s) = (p.translation, p.rotation, p.scale);
                    vec![t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z]
                }),
            ];
            (code, bad, passes, expanded)
        });
        let (code, bad, passes, expansion) = match row {
            Ok(r) => r,
            Err(e) => {
                std::panic::set_hook(hook);
                eprintln!("seed {SEED:x} row {i} tokens {pieces:?} bytes {data:02x?} length {n} probe {probe}");
                eprintln!("{:?}", e.downcast_ref::<String>());
                std::panic::resume_unwind(e)
            }
        };
        rows += 1;
        expanded += expansion as u64;
        status[code as usize] += 1;
        invalid += bad as u64;
        for j in 0..4 {
            success[j] += passes[j] as u64;
        }
    }
    std::panic::set_hook(hook);
    assert!([0, 2, 3, 6].iter().all(|&j| status[j] > 0));
    assert!(success.iter().all(|&v| v > 0 && v < rows));
    println!("{{\"seed\":\"{SEED:x}\",\"rows_per_entry\":{rows},\"expanded\":{expanded},\"typed_status\":{status:?},\"invalid_utf8\":{invalid},\"decoded_by_kind\":{success:?}}}");
}
