#![allow(dead_code, unused_imports)]
use exact_game_playtest::*;
mod types {
    pub use exact_game_playtest::*;
}
mod original {
    include!(concat!(env!("PLAYTEST"), "/src/json/parse.rs"));
}
mod mixed {
    include!(concat!(env!("WORK"), "/native-src/json/parse.rs"));
}
mod original_bounds {
    include!(concat!(env!("WORK"), "/actionability.rs"));
}
mod mixed_bounds {
    include!(concat!(env!("WORK"), "/native-src/actionability.rs"));
}

fn zero_bounds() -> usize {
    use exact_game_core::{Entity, Owner};
    use std::rc::Rc;
    let mut snap: LookSnapshot = include!(concat!(env!("WORK"), "/snapshot.rs"));
    snap.seen.truncate(2);
    snap.view_size_px = [100, 100];
    let owner = Owner::Entity(Entity {
        index: 1,
        generation: 1,
    });
    let mut checked = 0;
    for signs in 0u32..256 {
        for (i, row) in snap.seen.iter_mut().enumerate() {
            row.owner = owner.clone();
            for (j, coord) in row.rect_px.iter_mut().enumerate() {
                *coord = f32::from_bits(((signs >> (4 * i + j)) & 1) << 31);
            }
        }
        let a = original_bounds::resolve_owner_actionability(&snap, &owner).unwrap();
        let b = mixed_bounds::resolve_owner_actionability(&snap, &owner).unwrap();
        assert_eq!(
            a.rect_px.map(f32::to_bits),
            b.rect_px.map(f32::to_bits),
            "signs={signs}"
        );
        checked += 1;
    }
    checked
}

mod pixel_edges {
    include!(concat!(env!("WORK"), "/pixel.rs"));

    #[derive(Clone)]
    struct Geometry(usize, f32);

    impl Geometry {
        fn scene(&self, read: &Read<'_>, view: ViewId) -> Option<(IdScene, ProducerIdTable)> {
            let (mut scene, table) = CounterAdapter.build_id_scene(read, view)?;
            let item = &mut scene.items[0];
            if self.0 < 16 {
                item.mvp[self.0 / 4][self.0 % 4] = self.1;
            } else {
                let v = &mut item.vertices[(self.0 - 16) / 5];
                let j = (self.0 - 16) % 5;
                if j < 3 {
                    v.position[j] = self.1;
                } else {
                    v.uv[j - 3] = self.1;
                }
            }
            Some((scene, table))
        }
    }

    macro_rules! adapter {
        ($lib:ident) => {
            impl $lib::PlaytestAdapter<CounterGame> for Geometry {
                fn build_id_scene(
                    &self,
                    read: &Read<'_>,
                    view: ViewId,
                ) -> Option<(IdScene, ProducerIdTable)> {
                    self.scene(read, view)
                }
            }
        };
    }
    adapter!(exact_game_playtest);
    adapter!(ported);

    pub(super) fn check() -> usize {
        let mut count = 0;
        for i in 0..36 {
            for bits in [
                0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc01234, 0xffc00001,
                0x3f800000,
            ] {
                let g = Geometry(i, f32::from_bits(bits));
                let a = PlaytestSession::<CounterGame, _>::new(
                    CounterArgs::default(),
                    42,
                    id_v1(),
                    g.clone(),
                )
                .unwrap();
                let b = ported::PlaytestSession::<CounterGame, _>::new(
                    CounterArgs::default(),
                    42,
                    id_v1(),
                    g,
                )
                .unwrap();
                for (x, y) in [(0, 0), (8, 8), (15, 15), (16, 8)] {
                    let original = a.pick_pixel(x, y, ViewId(0));
                    let mixed = b.pick_pixel(x, y, ViewId(0));
                    assert_eq!(
                        format!("{original:?}"),
                        format!("{mixed:?}"),
                        "component {i} {bits:x} pixel {x},{y}"
                    );
                    count += 1;
                }
            }
        }
        count
    }
}

mod fixture {
    include!(concat!(env!("WORK"), "/game.rs"));
    fn pair() -> (
        PlaytestSession<TestGame, crate::NoopAdapter>,
        ported::PlaytestSession<TestGame, ported::NoopAdapter>,
    ) {
        let id = Identity {
            logic: 7,
            content: 1,
        };
        (
            PlaytestSession::new(TestArgs::default(), 42, id, crate::NoopAdapter).unwrap(),
            ported::PlaytestSession::new(TestArgs::default(), 42, id, ported::NoopAdapter).unwrap(),
        )
    }
    use super::{mixed, original, MAX_JSON_LINE_BYTES};
    use std::io::BufReader;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    struct Rng(u64);
    impl Rng {
        fn n(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }
        fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
            items[self.n(items.len())]
        }
        fn value(&mut self, depth: usize) -> String {
            match self.n(if depth == 0 { 5 } else { 8 }) {
                0 => self
                    .pick(&[
                        "null",
                        "true",
                        "false",
                        "01",
                        "-0",
                        "-0.0",
                        "1e999",
                        "1e-999",
                        "[]",
                        "{}",
                        "\"a\\uD800\\uDC00\"",
                        "\"\\udc00\"",
                        "\"\\u0000\"",
                        "\"\\u00gg\"",
                        "\"\\q\"",
                        "\"😀\"",
                        "\"\n\"",
                        "\"\t\"",
                        "\r\n",
                        "",
                    ])
                    .into(),
                1 => format!(
                    "{}{}.{}e{}{}",
                    self.pick(&["", "-", "+"]),
                    self.n(100000),
                    self.n(10000),
                    self.pick(&["", "+", "-"]),
                    self.n(360)
                ),
                2 => format!("{}{}", self.pick(&["", "-", "0"]), self.0),
                3 => format!(
                    "\"{}{}\"",
                    self.pick(&["", "x", "é", "\\", "\\\\", "\\u", "\\\""]),
                    self.n(128) as u8 as char
                ),
                4 => format!("{}", self.n(5)),
                5 => format!("[{},\r\n{}]", self.value(depth - 1), self.value(depth - 1)),
                6 => format!(
                    r#"{{"x":{}, "x":{}}}"#,
                    self.value(depth - 1),
                    self.value(depth - 1)
                ),
                _ => format!(r#"{{"{}":{}}}"#, self.n(256), self.value(depth - 1)),
            }
        }
        fn request(&mut self, i: usize) -> String {
            if i % 16384 < 3 {
                return format!("\"{}\"", "a".repeat(MAX_JSON_LINE_BYTES - 3 + i % 16384));
            }
            let v = self.value(3);
            match self.n(11) {
                0 => {
                    let n = 30 + self.n(6);
                    format!("{}{}{}", "[".repeat(n), v, "]".repeat(n))
                }
                1 => format!(
                    r#"{{"op":"step","id":{},"ticks":{},"observe":{}}}"#,
                    self.n(256),
                    self.n(11),
                    v
                ),
                2 => format!(
                    r#"{{"op":"observe","mask":{},"filter":{},"view":{}}}"#,
                    v,
                    self.value(1),
                    self.n(10)
                ),
                3 => format!(
                    r#"{{"op":"batch","steps":[{{"op":"step","ticks":1}},{}],"stop_on_error":{}}}"#,
                    v,
                    self.n(2) == 0
                ),
                4 => format!(
                    r#"{{"op":"input","kind":"{}","player":0,"view":1,"action":"right","position":[0,1],"from":[0,0],"to":[2,1],"steps":{},"name":"x","value":{},"topic":"ping","payload_hex":"{:x}"}}"#,
                    self.pick(&[
                        "press",
                        "release",
                        "release_all",
                        "reset_input",
                        "tap",
                        "axis",
                        "pointer",
                        "drag",
                        "flick",
                        "detent_drag",
                        "longpress",
                        "click_owner",
                        "message",
                        ""
                    ]),
                    self.n(6),
                    v,
                    self.0
                ),
                5 => format!(
                    r#"{{"op":"run_until","stop":{{"{}":{}}},"max_ticks":{}}}"#,
                    self.pick(&["ticks", "event", "fact", "any", "all", ""]),
                    v,
                    self.n(10)
                ),
                6 => format!(
                    r#"{{"op":"{}","name":"{}","id":{}}}"#,
                    self.pick(&[
                        "restore",
                        "checkpoint",
                        "pick_pixel",
                        "replay_capsule",
                        "verify_held_save",
                        "unknown"
                    ]),
                    self.n(10),
                    v
                ),
                7 => format!(
                    r#"{{"op":"observe","id":{},"mask":["state","{}"]}}"#,
                    v,
                    self.pick(&[
                        "events",
                        "looks",
                        "audio",
                        "screenshot",
                        "facts",
                        "facts_delta",
                        ""
                    ])
                ),
                _ => v,
            }
        }
    }

    fn equal(a: &original::Json, b: mixed::Json) {
        use original::Json::*;
        let p = b.p as usize;
        let x = b.t[p + 1];
        let tag = match a {
            Null => 0,
            Bool(v) => {
                assert_eq!(x, *v as u64);
                1
            }
            Int(v) => {
                assert_eq!(x, *v as u64);
                2
            }
            Float(v) => {
                assert!(x == v.to_bits() || v.is_nan() && f64::from_bits(x).is_nan());
                3
            }
            Str(v) => {
                assert_eq!(v, b.text(x));
                4
            }
            Arr(v) => {
                let children = b.as_arr("").unwrap();
                assert_eq!(v.len(), children.len());
                for (e, k) in v.iter().zip(children) {
                    equal(e, k)
                }
                5
            }
            Obj(v) => {
                let mut key = p + 2;
                while key < x as usize {
                    assert_eq!(b.t[key], 4);
                    assert!(v.get(&b.text(b.t[key + 1]).to_owned()).is_some());
                    key += 2;
                    key = if b.t[key] >= 5 {
                        b.t[key + 1] as usize
                    } else {
                        key + 2
                    };
                }
                assert_eq!(key, x as usize);
                for (name, e) in v.iter() {
                    equal(e, b.get(name).unwrap())
                }
                6
            }
        };
        assert_eq!(b.t[p], tag)
    }

    fn capacity() -> usize {
        let (mut a, mut b) = pair();
        a.set_max_step_budget(u64::MAX).unwrap();
        b.set_max_step_budget(u64::MAX).unwrap();
        macro_rules! flick {
            ($session:ident, $x:expr) => {
                $session.flick_leased(
                    Player(0),
                    ViewId(0),
                    [$x, 0.],
                    [1., 1.],
                    u64::MAX,
                    true,
                    [2, 2],
                    1.,
                    None,
                )
            };
        }
        let invalid = flick!(a, f32::NAN).unwrap_err();
        assert_eq!(
            format!("{invalid:?}"),
            format!("{:?}", flick!(b, f32::NAN).unwrap_err())
        );
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let stock = catch_unwind(AssertUnwindSafe(|| flick!(a, 0.)));
        let mixed = catch_unwind(AssertUnwindSafe(|| flick!(b, 0.)));
        std::panic::set_hook(hook);
        let mut checked = 0;
        for payload in [stock.unwrap_err(), mixed.unwrap_err()] {
            let text = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
            assert_eq!(text, Some("capacity overflow"));
            checked += 1;
        }
        checked
    }

    fn chunk_boundaries() -> usize {
        let mut checked = 0;
        for len in [0, 49151, 49152, 49153, 98305] {
            let input = vec![255; len];
            let encoded = crate::base64_encode(&input);
            assert_eq!(encoded, ported::base64_encode(&input));
            checked += 1;
            for text in [
                encoded.clone(),
                format!(" TQ==\n{encoded}\tT Q=="),
                format!("!AAA{encoded}A"),
                format!("AA=A{encoded}!!!!"),
                format!("{encoded}AA=A"),
            ] {
                assert_eq!(
                    crate::base64_decode(&text).map_err(|e| format!("{e:?}")),
                    ported::base64_decode(&text).map_err(|e| format!("{e:?}"))
                );
                checked += 1;
            }
        }
        checked
    }

    pub(super) fn parser_edges() -> usize {
        let mut n = 0;
        for size in [65535, 65536, 65537, 1048576] {
            let text = format!("\"{}\"", "a".repeat(size - 2));
            let original = original::Parser::parse(&text).unwrap();
            let parsed = mixed::Parser::parse(&text).unwrap();
            equal(&original, parsed.root());
            let (mut a, mut b) = pair();
            let reply = handle_json_line(&mut a, &text);
            assert_eq!(reply, ported::handle_json_line(&mut b, &text));
            n += 1;
        }
        n
    }

    include!(concat!(env!("WORK"), "/flick.rs"));

    // Exercise values JSON cannot spell through the typed Rust API. Drive
    // equality includes exact f32 bytes for accepted axis events.
    fn float_edges() -> usize {
        let mut count = 0;
        let mut snap: LookSnapshot = include!(concat!(env!("WORK"), "/snapshot.rs"));
        snap.seen.truncate(1);
        let owner = snap.seen[0].owner.clone();
        let mut r = Rng(0xdac0_21ff);
        let bits = [
            0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc01234, 0xffc00001,
            0x7f7fffff, 0x3f800000, 0xbf800000,
        ];
        for word in bits
            .into_iter()
            .chain((0..256).map(|_| r.n(1usize << 32) as u32))
        {
            let f = f32::from_bits(word);
            let mut out = [0; 48];
            let n = pt::pt_fixed(word, &mut out).unwrap() as usize;
            assert_eq!(format!("{f:.3}").as_bytes(), &out[..n], "fixed {word:x}");
            count += 1;
            for j in 0..6 {
                let mut coords = [1., 2., 12., 20., 3., 5.];
                coords[j] = f;
                let row = &mut snap.seen[0];
                row.rect_px = coords[..4].try_into().unwrap();
                row.visible_point_px = Some([coords[4], coords[5]]);
                row.visible_pixels = Some(1);
                let a = super::original_bounds::resolve_owner_actionability(&snap, &owner).unwrap();
                let b = super::mixed_bounds::resolve_owner_actionability(&snap, &owner).unwrap();
                assert_eq!(a.rect_px.map(f32::to_bits), b.rect_px.map(f32::to_bits));
                assert_eq!(
                    a.action_point_px.map(|v| v.map(f32::to_bits)),
                    b.action_point_px.map(|v| v.map(f32::to_bits))
                );
                count += 1;
            }
            for j in 0..5 {
                let mut v = [3., 5., 7., 8., 1.];
                v[j] = f;
                let [x, y, u, w, z] = v;
                let p = Player(0);
                let view = ViewId(42);
                let size = [320, 240];
                let (mut a, mut b) = pair();
                macro_rules! same {
                    ($op:ident($($arg:expr),*)) => {{
                        let left = a.$op($($arg),*);
                        let right = b.$op($($arg),*);
                        assert_eq!(format!("{left:?}"),format!("{right:?}"),"{} {word:x} {j}",stringify!($op));
                        count += 1;
                    }};
                }
                if j < 2 {
                    same!(axis(p, "analog", [x, y]));
                }
                if j < 2 || j == 4 {
                    same!(pointer(p, view, PointerPhase::Down, x, y, size, z));
                    same!(reset_input(p));
                }
                same!(drag(p, view, [x, y], [u, w], 3, size, z));
                assert_eq!(
                    a.export_drive_bytes().unwrap(),
                    b.export_drive_bytes().unwrap()
                );
                if j < 4 {
                    for mode in [1, 2] {
                        compare_flick(mode, [x, y], [u, w], 50., 60.);
                        count += 1;
                    }
                }
            }
        }
        for f in [
            0.,
            -0.,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::from_bits(1),
            f64::MAX,
            1.,
        ] {
            for mode in [1, 2] {
                compare_flick(mode, [0., -0.], [1., 2.], f, 60.);
                compare_flick(mode, [0., -0.], [1., 2.], 50., f);
                count += 2;
            }
        }
        count
    }

    fn compare_flick(mode: u32, from: [f32; 2], target: [f32; 2], ms: f64, hz: f64) {
        let stock = resolve_flick_params(
            from,
            (mode == 1).then_some(target),
            (mode == 2).then_some(target),
            None,
            Some(ms),
            hz,
        );
        let mut d = [0; 3];
        let result = pt::pt_flick(
            mode | 8,
            from[0].to_bits(),
            from[1].to_bits(),
            target[0].to_bits(),
            target[1].to_bits(),
            0,
            ms.to_bits(),
            hz.to_bits(),
            &mut d,
        )
        .unwrap();
        match stock {
            Ok(([x, y], n)) => {
                assert_eq!(result, 0);
                assert_eq!(d, [n, x.to_bits().into(), y.to_bits().into()]);
            }
            Err(PlaytestError::NonFiniteInput(field)) => {
                assert_eq!(result, if field == "flick.to" { 7 } else { 6 })
            }
            Err(PlaytestError::InvalidScale(msg)) => {
                assert_eq!(result, if msg.starts_with("tick_hz") { 1 } else { 3 })
            }
            Err(err) => panic!("{err:?}"),
        }
    }

    pub(super) fn compare() {
        let float_edges = float_edges();
        let geometry_edges = super::pixel_edges::check();
        let zero_pairs = super::zero_bounds();
        let long_strings = parser_edges();
        let panics = capacity();
        let chunks = chunk_boundaries();
        const SEED: u64 = 0xc0de3ead;
        let mut r = Rng(SEED);
        let (mut a, mut b) = pair();
        let save = a.save_bytes();
        let recording = a.export_capsule_bytes().unwrap();
        let actions = vec!["right".to_string()];
        let mut calls = std::collections::BTreeMap::new();
        let mut refusals = std::collections::BTreeMap::new();
        macro_rules! count {
            ($key:literal,$bad:expr) => {{
                *calls.entry($key).or_insert(0usize) += 1;
                *refusals.entry($key).or_insert(0usize) += usize::from($bad);
            }};
        }
        for i in 0..1_001_000usize {
            if i % 2048 == 0 {
                (a, b) = pair();
                a.set_max_step_budget(8).unwrap();
                b.set_max_step_budget(8).unwrap();
            }
            let state = r.0;
            let mut s = r.request(i);
            if i % 13 == 7 && s.len() < 1024 {
                let depth = 1 + r.n(17);
                for _ in 0..depth {
                    s = format!(
                        r#"{{"op":"batch","steps":[{{"op":"step","ticks":1}},{}],"stop_on_error":{}}}"#,
                        s,
                        r.n(2) == 0
                    );
                }
            }
            let mut raw: Vec<u8> = (0..r.n(48)).map(|_| r.n(256) as u8).collect();
            raw.push(i as u8);
            let mut line = if i % 4 == 0 {
                raw.clone()
            } else {
                s.as_bytes().to_vec()
            };
            line.extend(r.pick(&["", "\n", "\r\n", "\n\n", "\r"]).as_bytes());
            let chunk = 1 + r.n(64);
            let mut header = if i % 3 == 0 {
                raw.clone()
            } else {
                save[..r.n(save.len() + 1)].to_vec()
            };
            if !header.is_empty() {
                let k = r.n(header.len().min(28));
                header[k] = i as u8;
            }
            let capsule = match i % 1024 {
                0 => recording.as_slice(),
                1..=511 => &recording[..state as usize % recording.len()],
                _ => raw.as_slice(),
            };
            let held = if i % 1024 == 0 {
                save.as_slice()
            } else {
                &header
            };
            let enc = crate::base64_encode(&raw);
            let coded = match i % 5 {
                0 => enc.clone(),
                1 => s.clone(),
                2 => format!("{:x}", state),
                3 => format!(
                    "{}{}",
                    &enc[..r.n(enc.len() + 1)],
                    r.pick(&["===", "=!", "==", "/", "é", "+0", "\0"])
                ),
                _ => String::from_utf8_lossy(&raw).into_owned(),
            };
            let result = catch_unwind(AssertUnwindSafe(|| {
                assert_eq!(enc, ported::base64_encode(&raw));
                count!("base64_encode", false);
                let d = crate::base64_decode(&coded);
                count!("base64_decode", d.is_err());
                assert_eq!(
                    d.map_err(|e| format!("{e:?}")),
                    ported::base64_decode(&coded).map_err(|e| format!("{e:?}"))
                );
                let h = original::hex_decode(&coded);
                count!("hex_decode", h.is_err());
                assert_eq!(
                    h.map_err(|e| format!("{e:?}")),
                    mixed::hex_decode(&coded).map_err(|e| format!("{e:?}"))
                );
                let id = Sim::identity_of(&header);
                count!("identity_of", id.is_err());
                assert_eq!(
                    id.is_ok_and(|id| id
                        != Identity {
                            logic: 7,
                            content: 1
                        }),
                    pt::pt_identity_changed(&header, 7, 1).unwrap()
                );
                let replay = a.replay_capsule_bytes(capsule);
                count!("replay_capsule_bytes", replay.is_err());
                assert_eq!(
                    format!("{replay:?}"),
                    format!("{:?}", b.replay_capsule_bytes(capsule))
                );
                let candidate = if i % 2 == 0 { capsule } else { &raw };
                let baseline = if i % 257 == 0 {
                    recording.as_slice()
                } else {
                    capsule
                };
                let cmp = a.compare_capsule_bytes(baseline, candidate);
                count!("compare_capsule_bytes", cmp.is_err());
                assert_eq!(
                    format!("{cmp:?}"),
                    format!("{:?}", b.compare_capsule_bytes(baseline, candidate))
                );
                let ticks = state % 11;
                let keys = &actions[..i % 2];
                let base = (i % 7 == 0).then_some(save.as_slice());
                let x = a.verify_held_save(held, ticks, keys, base);
                count!("verify_held_save", x.is_err());
                let y = b.verify_held_save(held, ticks, keys, base);
                match (x, y) {
                    (Ok(x), Ok(y)) => {
                        assert_eq!(x.outcome.as_str(), y.outcome.as_str());
                        assert_eq!(x.refusal, y.refusal);
                        assert_eq!(x.end_tick, y.end_tick);
                        assert_eq!(x.world_hash, y.world_hash);
                        assert_eq!(x.identity_changed, y.identity_changed);
                        assert_eq!(x.world_hash_matched, y.world_hash_matched);
                        assert_eq!(x.first_difference, y.first_difference);
                        assert_eq!(x.candidate_save, y.candidate_save);
                    }
                    (x, y) => assert_eq!(format!("{x:?}"), format!("{y:?}")),
                }
                {
                    let v = original::Parser::parse(&s);
                    count!("parse", v.is_err());
                    match (v, mixed::Parser::parse(&s)) {
                        (Ok(v), Ok(k)) => equal(&v, k.root()),
                        (Err(e), Err(f)) => assert_eq!(format!("{e:?}"), format!("{f:?}")),
                        (Err(e), _) => panic!("K accepted {e:?}"),
                        (_, Err(e)) => panic!("K refused {e:?}"),
                    }
                }
                let reply = handle_json_line(&mut a, &s);
                count!("handle_json_line", reply.contains("\"ok\":false"));
                assert_eq!(reply, ported::handle_json_line(&mut b, &s));
                let (mut x, mut y) = (vec![], vec![]);
                crate::run_stdio_jsonl(&mut a, BufReader::with_capacity(chunk, &line[..]), &mut x)
                    .unwrap();
                ported::run_stdio_jsonl(&mut b, BufReader::with_capacity(chunk, &line[..]), &mut y)
                    .unwrap();
                count!(
                    "run_stdio_jsonl",
                    x.windows(10).any(|s| s == b"\"ok\":false")
                );
                assert_eq!(x, y);
            }));
            if result.is_err() {
                eprintln!("seed={SEED} i={i} state={state} request={s:?} raw={raw:?} coded={coded:?} header={header:?} capsule={capsule:?} chunk={chunk} line={line:?}");
                std::process::exit(1)
            }
        }
        println!(
            r#"{{"geometry_edges":{geometry_edges},"float_edges":{float_edges},"seed":{SEED},"zero_pairs":{zero_pairs},"long_strings":{long_strings},"capacity_panics":{panics},"chunk_checks":{chunks},"calls":{calls:?},"refusals":{refusals:?}}}"#
        );
    }
}
fn main() {
    fixture::compare()
}
