// Appended only to the example's copy of the original Rust root.
use exact_game_hosted::{HostedWorld as Adapter, k};
const SEED: u64 = 0x00a9_d53f_e731;
const RUNS: usize = 1_000_000;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn at(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[0]
    }
    fn part<'a>(&mut self, choices: &[&'a [u8]]) -> &'a [u8] {
        choices[self.at(choices.len())]
    }
    fn corrupt(&mut self, b: &mut Vec<u8>, i: usize) {
        let pos = self.at(b.len().max(1));
        match i % 11 {
            0 if !b.is_empty() => b[pos] = i.to_le_bytes()[0],
            1 => b.truncate(pos),
            2 => b.insert(pos, self.byte()),
            3 => b.push(self.byte()),
            4 if !b.is_empty() => b[pos] ^= 128,
            _ => (),
        }
    }
}

#[derive(Default)]
struct Count {
    compared: usize,
    refused: usize,
}
impl Count {
    fn add(&mut self, bad: bool) {
        self.compared += 1;
        self.refused += usize::from(bad);
    }
    fn finish(&self, name: &str) {
        println!("{name} {SEED} {} {}", self.compared, self.refused);
    }
}
fn snapshots() {
    let mut r = Rng(SEED);
    let expected = publications::reference_snapshot();
    let mut rows = [0u32; 24];
    let mut state = [0; 4];
    let mut key = vec![0; 65536];
    let mut stack = vec![0; 65536];
    let mut out = vec![0; 65536];
    let mut b = Vec::new();
    let mut count = Count::default();
    assert_eq!(k::hw_declare(&mut rows, 0, b"b", 0, 0, true).unwrap(), 12);
    assert_eq!(k::hw_declare(&mut rows, 12, b"ba", 1, 1, true).unwrap(), 24);
    assert_eq!(k::hw_index(&mut rows, b"ba").unwrap(), 24);
    for i in 0..RUNS {
        b.clear();
        b.extend(r.part(&[b"{", b" {\n", b"\t{\r\n", b"{"]));
        for member in 0..r.at(5) {
            if member > 0 {
                b.extend(r.part(&[b",", b",\n", b" ,\r\n"]));
            }
            b.extend(r.part(&[
                br#""a""#,
                br#""\u0061""#,
                br#""b""#,
                br#""x""#,
                br#""""#,
                br#""\uD800""#,
                br#""\uD83D\uDC39""#,
            ]));
            b.extend(r.part(&[b":", b":\t", b" \n: "]));
            let mut close = Vec::new();
            for _ in 0..r.at(6) {
                if r.byte() & 1 == 0 {
                    b.extend(b"[\n");
                    close.push(b']');
                } else {
                    b.extend(br#"{"v":"#);
                    close.push(b'}');
                }
            }
            match r.at(5) {
                0 => {
                    b.extend(format!("{}.{:04}e-{}", r.next(), r.at(10000), r.at(1500)).as_bytes())
                }
                1 => {
                    b.push(b'"');
                    for _ in 0..r.at(10) {
                        b.extend(r.part(&[
                            b"abc",
                            b"\\n",
                            b"\\u0000",
                            b"\\uDEAD",
                            b"\r",
                            b"\\\"",
                            b"\xff",
                            "é".as_bytes(),
                        ]));
                    }
                    b.push(b'"');
                }
                _ => b.extend(r.part(&[
                    b"true",
                    b"null",
                    b"false",
                    b"[]",
                    b"{}",
                    b"-0",
                    b"1.00",
                    b"-1e999",
                    b"01",
                    b"1.",
                    b"[1,2]",
                    b"[true,]",
                    br#""\ud800""#,
                    br#""\u00fg""#,
                ])),
            }
            b.extend(close.into_iter().rev());
        }
        b.extend(b"} ");
        r.corrupt(&mut b, i);
        if i < 3 {
            b.clear();
            b.extend(br#"{"a":""#);
            b.resize(65533 + i, b'q');
            b.extend(b"\"}");
        } else if i == 3 {
            b.clear();
            b.extend(br#"{"unknown":"#);
            b.extend(vec![b'['; 32000]);
            b.extend(b"0");
            b.extend(vec![b']'; 32000]);
            b.push(b'}');
        }
        let want = expected(&b);
        let got = match k::hw_snapshot(&mut state, &mut rows, b"ba", &b, &mut stack, &mut key) {
            Ok(true) => {
                let n = k::hw_object(&rows, b"ba", &b, &mut out).unwrap();
                assert_ne!(n, u32::MAX, "snapshot {i}: {b:?}");
                Ok(std::str::from_utf8(&out[..n as usize]).unwrap())
            }
            Ok(false) => Err("invalid saved publication record; keep it aside"),
            Err(e) => panic!("snapshot {i}: {e:?} {b:?}"),
        };
        assert_eq!(
            got,
            want.as_deref().map_err(|e| e.0.as_str()),
            "snapshot {i}: {b:?}"
        );
        count.add(got.is_err());
    }
    count.finish("snapshot");
}

fn plain_values() {
    use data::Shape::*;
    let mut r = Rng(SEED);
    let mut count = Count::default();
    let mut out = vec![0; 65536];
    let mut b = Vec::new();
    let mut stack = vec![0; 256];
    let mut schemas = vec![
        Bool,
        U8,
        U16,
        U32,
        U64,
        I8,
        I16,
        I32,
        I64,
        F32,
        F64,
        Str(data::Cap::NONE),
        Seq(Box::new(U8), data::Cap::NONE),
        Array(Box::new(U8), 3),
        Option(Box::new(U16)),
        Record(data::Record {
            id: 0,
            name: "Test",
            retired: Default::default(),
            fields: vec![
                data::Field {
                    tag: 0,
                    name: "a",
                    shape: U8,
                    default: None,
                },
                data::Field {
                    tag: 1,
                    name: "x\n",
                    shape: Option(Box::new(U8)),
                    default: None,
                },
            ],
        }),
        Enum(data::Enum {
            id: 0,
            name: "Choice",
            variants: ["first", "last"]
                .into_iter()
                .enumerate()
                .map(|(j, name)| data::Variant {
                    name,
                    tag: j.try_into().unwrap(),
                    fields: vec![],
                    retired: Default::default(),
                    planned: Default::default(),
                })
                .collect(),
        }),
        Seq(
            Box::new(Array(Box::new(Option(Box::new(U8))), 2)),
            data::Cap::NONE,
        ),
    ];
    let mut deep = U8;
    for _ in 0..24 {
        deep = Array(Box::new(deep), 1);
    }
    schemas.push(deep);
    let packed: Vec<_> = schemas
        .iter()
        .map(exact_game_hosted::audit_schema)
        .collect();
    for i in 0..RUNS {
        b.clear();
        let tag = if i < 3 { 11 } else { r.at(schemas.len()) };
        let (schema, names) = &packed[tag];
        assert_eq!(
            k::hw_formed(schema, names).unwrap(),
            publications::reference_schema(&schemas[tag])
        );
        match tag {
            0 => b.push(if i % 3 == 0 { r.byte() } else { r.byte() & 1 }),
            1..=10 => {
                let width = [0, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8][tag];
                b.extend(&r.next().to_le_bytes()[..width]);
            }
            11 | 12 => {
                let len = if i < 3 { 65533 + i } else { r.at(32) };
                b.extend(u32::try_from(len).unwrap().to_le_bytes());
                if i < 3 {
                    b.resize(len + 4, b'q');
                } else {
                    for _ in 0..len {
                        b.push(if i % 3 == 0 { r.byte() } else { r.byte() & 127 });
                    }
                }
            }
            13 => b.extend(&r.next().to_le_bytes()[..3]),
            14 | 15 => {
                if tag == 15 {
                    b.push(r.byte());
                }
                let flag = r.byte() & 1;
                b.push(flag);
                if flag == 1 {
                    b.push(r.byte());
                    if tag == 14 {
                        b.push(r.byte());
                    }
                }
            }
            16 => {
                b.extend(u32::from(if i % 3 == 0 { r.byte() } else { r.byte() & 1 }).to_le_bytes())
            }
            17 => {
                let n = r.byte() & 7;
                b.extend(u32::from(n).to_le_bytes());
                for _ in 0..2 * n {
                    let flag = r.byte() & 1;
                    b.push(flag);
                    if flag == 1 {
                        b.push(r.byte());
                    }
                }
            }
            _ => b.push(r.byte()),
        }
        if i >= 3 {
            r.corrupt(&mut b, i);
        }
        let want = publications::reference_plain(&schemas[tag], &b);
        let n = k::hw_plain(schema, names, &b, &mut stack, &mut out)
            .unwrap_or_else(|e| panic!("plain {i} {tag}: {e:?} {b:?}"));
        let got = (n != u32::MAX).then(|| std::str::from_utf8(&out[..n as usize]).unwrap());
        assert_eq!(got, want.as_deref(), "plain {i} {tag} {b:?}");
        count.add(got.is_none());
    }
    count.finish("plain");
}

fn strings() {
    let mut r = Rng(SEED);
    let mut b = String::new();
    let mut w = [0u64; 38];
    let mut pin = [0; 32];
    let mut hex = Count::default();
    let mut origins = Count::default();
    k::hw_install(&mut w, 0).unwrap();
    for i in 0..RUNS {
        b.clear();
        let space = [
            "", " ", "\r\n", "\t", "\u{2003}", "\u{85}", "\u{a0}", "\u{3000}", "\u{200b}",
        ];
        b.push_str(space[r.at(space.len())]);
        let n = match i % 8 {
            0 => r.at(66),
            1 => 63,
            2 => 65,
            _ => 64,
        };
        for _ in 0..n {
            b.push(char::from(b"0123456789abcdefABCDEF"[r.at(22)]));
        }
        if i % 4 == 3 {
            b.push(char::from(i.to_le_bytes()[0]));
            b.remove(b.len() - char::from(i.to_le_bytes()[0]).len_utf8() - 1);
        }
        b.push_str(space[r.at(space.len())]);
        let want = decode_sha256_hex(&b);
        let got = match k::hw_unhex(b.as_bytes(), &mut pin).unwrap() {
            0 => Ok(pin),
            1 => Err("expected a 64-character hex SHA-256 digest for shader bundle pin"),
            2 => Err("invalid hex character in shader bundle SHA-256 pin"),
            n => panic!("hex {i} {n}: {b:?}"),
        };
        assert_eq!(
            got,
            want.map_err(|e| e.0)
                .as_ref()
                .map(|v| *v)
                .map_err(|e| e.as_str()),
            "hex {i}: {b:?}"
        );
        hex.add(got.is_err());
        b.clear();
        if i % 4 != 0 {
            b.push_str("\x01origin:");
        }
        b.push_str(["wake", "tool", "app", "device", "other", "", "TOOL", "🤝"][r.at(8)]);
        if i % 5 != 0 {
            b.push('\x01');
        }
        for _ in 0..r.at(15) {
            b.push(char::from(r.byte()));
        }
        if i == 0 {
            b.clear();
        } else if i == 1 {
            b.push_str(&"x".repeat(65536 - b.len()));
        }
        let (who, body) = Origin::read(&b);
        let parts = k::hw_command(&w, b.as_bytes()).unwrap();
        let start = usize::try_from(parts & 0xffff_ffff).unwrap();
        assert_eq!(
            (parts >> 32, &b[start..]),
            (who as u64, body),
            "origin {i}: {b:?}"
        );
        origins.add(false);
    }
    hex.finish("unhex");
    origins.finish("origin");
}

fn make_session() -> Session {
    let mut session = Session::new(7, 0);
    session
        .make(|| {
            Ok(exact_game_session::Origin::of::<
                exact_game_web_fixture::Drift,
            >(
                exact_game_web_fixture::IDENTITY,
                data::encode(&exact_game_web_fixture::Args::default()),
                exact_game_drift::SEED,
                |renderer| {
                    renderer.add(exact_game_drift::sprites());
                    renderer.add(exact_game_drift::meshes());
                },
            ))
        })
        .unwrap();
    session
}
fn envelopes() {
    let mut r = Rng(SEED);
    let mut count = Count::default();
    let mut stock = HostedWorld::new(make_session(), None).unwrap();
    let mut adapter = Adapter::new(make_session(), None).unwrap();
    let base = stock.save(WallTime(0)).unwrap();
    assert_eq!(base, adapter.save(WallTime(0)).unwrap());
    let mut at = 27;
    let mut parts = Vec::new();
    for _ in 0..4 {
        let n = u32::from_le_bytes(base[at..at + 4].try_into().unwrap()) as usize;
        parts.push(&base[at + 4..at + 4 + n]);
        at += 4 + n;
    }
    let mut b = Vec::new();
    for i in 0..RUNS {
        b.clear();
        b.extend(&base[..9]);
        b.extend(r.next().to_le_bytes());
        b.extend(r.next().to_le_bytes());
        b.push(r.byte() & 3);
        b.push(r.byte() & 1);
        let mut offsets = [0; 4];
        for j in 0..4 {
            offsets[j] = b.len();
            let payload = if j == 0 && i % 512 != 0 {
                &[][..]
            } else {
                parts[j]
            };
            b.extend(u32::try_from(payload.len()).unwrap().to_le_bytes());
            b.extend(payload);
        }
        let chosen = r.at(4);
        match i % 16 {
            0 => b[r.at(9)] = r.byte(),
            1 => b[25] = (i / 16).to_le_bytes()[0],
            2 => b[26] = (i / 16).to_le_bytes()[0],
            3..=6 => {
                let at = offsets[chosen];
                b[at..at + 4].copy_from_slice(&r.next().to_le_bytes()[..4]);
            }
            7 => b.push(r.byte()),
            8 => b.truncate(r.at(b.len())),
            9..=11 => {
                let p = r.at(b.len());
                b[p] ^= r.byte();
            }
            12 => {
                b.truncate(offsets[3]);
                let raw = r.part(&[b"[]", b"{}", b"\xff", b" ", br#"{"x":null}"#]);
                b.extend(u32::try_from(raw.len()).unwrap().to_le_bytes());
                b.extend(raw);
            }
            13 => {
                b[25] = 255;
                b.truncate(27);
            }
            _ => {}
        }
        if i % 512 == 0 {
            b[0..9].copy_from_slice(&base[..9]);
        }
        let now = WallTime(r.next());
        let want = stock
            .load(&b, now)
            .map(|()| (stock.least_origin, stock.focused, stock.returning))
            .map_err(|e| e.0);
        let got = adapter.audit_load(&b, now).map_err(|e| e.0);
        assert_eq!(got, want, "envelope {i}: {b:?}");
        count.add(got.is_err());
        if i % 512 == 0 {
            stock = HostedWorld::new(make_session(), None).unwrap();
            adapter = Adapter::new(make_session(), None).unwrap();
        }
    }
    assert!(count.refused < count.compared);
    count.finish("envelope");
}
fn main() {
    audit_edges();
    trim_scalars();
    field_order();
    snapshots();
    plain_values();
    strings();
    envelopes();
    pins();
    error_order();
    overflow();
}

fn pins() {
    let mut r = Rng(SEED);
    let mut count = Count::default();
    let mut data = Vec::new();
    for i in 0..RUNS {
        data.clear();
        let n = match i {
            0..=130 => i,
            131 => 65536,
            _ => r.at(100),
        };
        data.extend((0..n).map(|_| r.byte()));
        let mut expected = exact_gpu_manifest::sha256(&data);
        if i % 2 != 0 {
            expected[r.at(32)] ^= 1;
        }
        let ok = k::hw_pin(&data, &expected).unwrap();
        assert_eq!(ok, i % 2 == 0, "bundle digest {i}: {data:?}");
        count.add(!ok);
    }
    count.finish("pin");
}

fn error_order() {
    use exact_game_session::{At, GamepadAxis, core::PointerPhase};
    fn calls(w: &mut dyn World<DeviceEvent>) -> Vec<Option<String>> {
        let mut rows = vec![];
        macro_rules! offer {
            ($x:expr) => {{
                rows.push($x.err().map(|e| e.0));
            }};
        }
        let mut facts = ViewFacts {
            points: [0.0, 1.0],
            scale: 1.0,
            safe: [0.0; 4],
        };
        offer!(w.view(facts));
        for (fmt, g) in [
            (Format::Rgba16Float, 1),
            (Format::Rgba8Unorm, 0),
            (Format::Bgra8Unorm, 2),
            (Format::Rgba8Unorm, 2),
        ] {
            offer!(w.shaders(fmt, g, &mut |_| Ok(())));
        }
        for width in [f32::NAN, f32::INFINITY, -0.0, 0.49, 0.5, 8192.0, 8192.5] {
            facts.points[0] = width;
            offer!(w.view(facts));
        }
        facts.points = [64., 64.];
        for safe in [-1.0, -0.0, 0.0, f32::INFINITY, f32::NAN] {
            facts.safe[2] = safe;
            offer!(w.view(facts));
        }
        let at = HostTime(0);
        for n in [0, 65535, 65536, 65537] {
            offer!(w.admit(Input::Post {
                at,
                text: &"x".repeat(n)
            }));
        }
        for x in [
            0.,
            -0.,
            1.,
            -1.,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            9007199254740992.,
            9007199254740994.,
        ] {
            for event in [
                DeviceEvent::Motion([x, 0.]),
                DeviceEvent::Wheel([0., x]),
                DeviceEvent::Pad(0, Pad::Axis(GamepadAxis::LeftX, x as f32)),
                DeviceEvent::Pointer(At {
                    view: VIEW,
                    phase: PointerPhase::Down,
                    at: [0.; 2],
                    origin: [0.; 2],
                    ratio: x,
                }),
                DeviceEvent::Pointer(At {
                    view: ViewId(1),
                    phase: PointerPhase::Down,
                    at: [x, 0.],
                    origin: [0.; 2],
                    ratio: 1.,
                }),
            ] {
                offer!(w.admit(Input::Device { at, event }));
            }
        }
        offer!(w.admit(Input::Device {
            at,
            event: DeviceEvent::Focus(false)
        }));
        offer!(w.state(Event::Show, WallTime(5)));
        offer!(w.state(Event::Lose, WallTime(6)));
        offer!(w.shaders(Format::Bgra8Unorm, 2, &mut |_| Ok(())));
        offer!(w.state(Event::Detach, WallTime(8)));
        offer!(w.admit(Input::Post {
            at,
            text: &"x".repeat(65537)
        }));
        offer!(w.view(facts));
        offer!(w.shaders(Format::Rgba16Float, 0, &mut |_| Ok(())));
        rows
    }
    let mut count = Count::default();
    for (b, pin) in [
        (None, None),
        (None, Some([1; 32])),
        (Some(vec![1, 2]), Some([0; 32])),
        (Some(vec![1, 2]), Some(exact_gpu_manifest::sha256(&[1, 2]))),
    ] {
        let mut orig = HostedWorld::new(make_session(), b.clone()).unwrap();
        let mut k = Adapter::new(make_session(), b).unwrap();
        if let Some(p) = pin {
            orig = orig.with_bundle_sha256(p);
            k = k.with_bundle_sha256(p);
        }
        let expected = calls(&mut orig);
        let got = calls(&mut k);
        assert_eq!(got, expected, "refusal order {pin:?}");
        for row in got {
            count.add(row.is_some());
        }
    }
    for text in [
        "".to_string(),
        "g".repeat(63),
        "g".repeat(64),
        "A".repeat(64),
        "g".repeat(65),
    ] {
        let want = HostedWorld::new(make_session(), None)
            .unwrap()
            .with_bundle_sha256_hex(&text)
            .err()
            .map(|e| e.0);
        let got = Adapter::new(make_session(), None)
            .unwrap()
            .with_bundle_sha256_hex(&text)
            .err()
            .map(|e| e.0);
        assert_eq!(want, got, "pin error {text:?}");
        count.add(got.is_some());
    }
    for n in [0, 65535, 65536, 65537] {
        let mut orig = HostedWorld::new(make_session(), None)
            .unwrap()
            .with_record(move |_| Some("a".repeat(n)));
        let mut k = Adapter::new(make_session(), None)
            .unwrap()
            .with_record(move |_| Some("a".repeat(n)));
        let mut a = "unchanged".to_string();
        let mut b = a.clone();
        assert_eq!(
            format!("{:?}", orig.record(&mut a)),
            format!("{:?}", k.record(&mut b))
        );
        assert_eq!(a, b);
        count.add(a == "unchanged");
    }
    count.finish("refusals");
}

fn overflow() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let mut orig = HostedWorld::new(make_session(), None)
        .unwrap()
        .with_record(|_| Some("x".into()));
    let mut k = Adapter::new(make_session(), None)
        .unwrap()
        .with_record(|_| Some("x".into()));
    orig.record_seq = u64::MAX;
    k.audit_sequence(u64::MAX);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut count = Count::default();
    for w in [&mut orig as &mut dyn World<DeviceEvent>, &mut k] {
        let mut text = "unchanged".to_string();
        let p = catch_unwind(AssertUnwindSafe(|| w.record(&mut text)));
        let why = p.unwrap_err();
        let message = why
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| why.downcast_ref::<String>().map(String::as_str));
        assert_eq!(message, Some("attempt to add with overflow"));
        assert_eq!(text, "unchanged");
        count.add(true);
    }
    std::panic::set_hook(hook);
    count.finish("overflow");
}

// Independent audit cases exercise the real private Rust functions too.
fn audit_edges() {
    let mut count = Count::default();
    let mut stock = HostedWorld::new(make_session(), None).unwrap();
    let mut adapter = Adapter::new(make_session(), None).unwrap();
    let valid = stock.save(WallTime(0)).unwrap();
    for bytes in [&valid[..valid.len() - 1], &valid[..]] {
        for i in 0..3 {
            stock.push_haptic(WorldHaptic::new(i, 0.25, 0.75));
            adapter.push_haptic(WorldHaptic::new(i, 0.25, 0.75));
        }
        let want = stock.load(bytes, WallTime(1)).map_err(|e| e.0);
        let got = adapter.audit_load(bytes, WallTime(1)).map(|_| ()).map_err(|e| e.0);
        assert_eq!(got, want, "M02 restore length {}", bytes.len());
        let pending = stock.take_haptics();
        assert_eq!(pending.len(), if want.is_ok() { 0 } else { 3 });
        assert_eq!(adapter.take_haptics().len(), pending.len());
        count.add(want.is_err());
    }

    let shape = data::Shape::Str(data::Cap::NONE);
    let (schema, names) = exact_game_hosted::audit_schema(&shape);
    let mut out = vec![0; 65536];
    for suffix in [b"ab".as_slice(), b"abc"] {
        let mut data = u32::try_from(10922 + suffix.len()).unwrap().to_le_bytes().to_vec();
        data.resize(10926, 0x1f);
        data.extend(suffix);
        let want = publications::reference_plain(&shape, &data);
        let n = k::hw_plain(&schema, &names, &data, &mut [0; 4], &mut out).unwrap();
        let got = (n != u32::MAX).then(|| &out[..n as usize]);
        assert_eq!(got, want.as_deref().map(str::as_bytes), "M10 {suffix:?}");
        assert_eq!(got.is_some(), suffix.len() == 2);
        count.add(got.is_none());
    }

    let mut update = publications::reference_updates();
    let (mut state, mut rows) = ([0; 4], [0; 12]);
    assert_eq!(k::hw_declare(&mut rows, 0, b"a", 0, 0, true).unwrap(), 12);
    assert_eq!(k::hw_index(&mut rows, b"a").unwrap(), 12);
    let bytes = b"11221";
    for (i, byte) in bytes.iter().enumerate() {
        let (dirty, want) = update(&char::from(*byte).to_string());
        assert_eq!(k::hw_change(&mut rows, 0, 3, u32::try_from(i).unwrap(), 1).unwrap(), 0);
        assert_eq!(k::hw_poll(&mut state, &mut rows, bytes, &mut [0], true).unwrap(), 0);
        assert_eq!(k::hw_publish(&mut state, false).unwrap(), u32::from(dirty), "M12 {i}");
        let n = k::hw_object(&rows, b"a", bytes, &mut out).unwrap();
        assert_eq!(&out[..n as usize], want, "M12 {i}");
        count.add(false);
    }
    count.finish("audit_edges");
}

// Linear storage and a single K sort for descending keys. Check every
// field and every lookup. Elapsed time is reported, never used as a gate.
fn field_order() {
    let mut count = Count::default();
    for size in [1000usize, 5000] {
        let names: Vec<_> = (0..size).rev().map(|i| format!("field-{i:05}")).collect();
        let mut keys = Vec::with_capacity(11 * size);
        let mut rows = vec![0; 12 * size];
        for round in 0..13 {
            keys.clear();
            let mut used = 0;
            let start = std::time::Instant::now();
            for (id, name) in names.iter().enumerate() {
                let off = u32::try_from(keys.len()).unwrap();
                keys.extend(name.as_bytes());
                used = k::hw_declare(&mut rows, used, &keys, off, u32::try_from(id).unwrap(), true).unwrap();
            }
            assert_eq!(k::hw_index(&mut rows, &keys).unwrap() as usize, rows.len());
            eprintln!("reverse fields {size} round {round} ns {}", start.elapsed().as_nanos());
        }
        for (i, name) in names.iter().rev().enumerate() {
            let at = k::hw_find(&rows, &keys, name.as_bytes()).unwrap() as usize;
            assert_eq!(at, i * 12, "key {name}");
            assert_eq!(rows[at+2] as usize, size-1-i, "schema {name}");
            count.add(false);
        }
    }
    count.finish("reverse_fields");
}

// A wrapped 64-digit pin is accepted exactly for Rust whitespace.
fn trim_scalars() {
    let mut count = Count::default();
    let mut text = String::with_capacity(72);
    let mut pin = [0; 32];
    let digits = "a5".repeat(32);
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        text.clear();
        text.push(c);
        text.push_str(&digits);
        text.push(c);
        let want = decode_sha256_hex(&text);
        let status = k::hw_unhex(text.as_bytes(), &mut pin).unwrap();
        assert_eq!(status, u32::from(!c.is_whitespace()), "trim {c:?}");
        assert_eq!((status == 0).then_some(pin), want.ok(), "hex {c:?}");
        count.add(status != 0);
    }
    count.finish("trim_scalars");
}
