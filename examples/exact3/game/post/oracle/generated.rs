// Native differential against the stock post and render-core rlibs.
use exact_game_post::*;
use exact_game_render_core::ShaderSnippet;
mod k {
    include!(concat!(env!("W"), "/abi/post.rs"));
}
mod owner {
    include!(concat!(env!("W"), "/store/store.rs"));
}
include!(concat!(env!("W"), "/canonical.rs"));

const BITS: [u32; 9] = [
    0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00000, 1, 0x80000001, 0x3f800000, 0x7f7fffff,
];
// Compare arithmetic NaNs by class while keeping signed zero and finite bits exact.
fn bits(x: f32) -> u32 {
    if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() }
}
fn floats() -> (usize, usize, u32) {
    let mut count = 0;
    let mut platform = 0;
    let mut worst = 0;
    for (i, x) in BITS.into_iter().map(f32::from_bits).enumerate() {
        for c in [ToneCurve::None, ToneCurve::Reinhard, ToneCurve::Filmic] {
            assert_eq!(
                bits(k::gp_tone(c as u32, x).unwrap()),
                bits(c.map(x)),
                "tone {i} {c:?}"
            );
        }
        for (mode, p) in [
            LookPreset::daylight(x),
            LookPreset::golden_hour(x),
            LookPreset::twilight(x),
            LookPreset::night(x),
        ]
        .into_iter()
        .enumerate()
        {
            let mut w = [0; 27];
            assert!(k::gp_preset(mode as u32, x.to_bits(), &mut w).unwrap());
            assert_eq!(w[13], p.grade.exposure.to_bits());
        }
        for lane in 0..6 {
            let mut a = [0., 1., 1., 0.4, 1., 0.03];
            a[lane] = x;
            let [exposure, contrast, saturation, r, g, b] = a;
            let v = AgX {
                exposure,
                contrast,
                saturation,
            };
            let mut got = [0.; 3];
            assert!(k::gp_agx(exposure, contrast, saturation, r, g, b, &mut got).unwrap());
            let expected = canonical(v, [r, g, b]).map(bits);
            assert_eq!(got.map(bits), expected, "agx {a:?}");
            let stock = v.map_rgb([r, g, b]).map(bits);
            platform += usize::from(stock != expected);
            for (l, h) in stock.into_iter().zip(expected) {
                worst = worst.max(l.abs_diff(h));
            }
            count += 1;
        }
    }
    (count, platform, worst)
}
fn grammar(i: usize) -> String {
    let body = [
        "fn effect(){}",
        "fn effect(){helper();}",
        "fn effect(){a.helper();}",
        "fn effect(){let helper=1;}",
        "fn effect(helper:u32){}",
        "fn effect(){let v=1.2;}",
        "fn effect(){}/*",
        "",
    ];
    let head = [
        "",
        "fn helper(){}",
        "struct S{helper:u32}",
        "const helper=0;",
        "var<private> helper:u32;",
        "@builtin(position) fn position(){}",
        "override helper:u32;",
        "alias helper=u32;",
    ];
    let separator = [
        "\n",
        "//fn helper()\r",
        "/* \n /* {} */ */",
        "\u{2028}",
        "\u{85}",
        "\u{200e}",
        " ",
        "// x\u{2029}",
    ];
    let mut s = format!(
        "{}{}{}",
        head[i % 8],
        separator[(i / 8) % 8],
        body[(i / 64) % 8]
    );
    if i % 11 == 0 {
        s.push_str("/*α*/");
    }
    if i == 0 {
        s.clear();
    }
    if i == 1 {
        s.push_str(&"/*".repeat(4096));
        s.push_str(&"*/".repeat(4096));
    }
    if i == 2 {
        s.push_str(&"z".repeat(65536));
    }
    if i >= 512 {
        s.push(char::from((i / 512) as u8));
        s.push_str(&format!(" /*{i}*/"));
    }
    s
}
mod stage {
    include!(concat!(env!("W"), "/stage/stage.rs"));
}
include!(concat!(env!("W"), "/text.rs"));

fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let (agx, platform, worst) = floats();
    let mut session = owner::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    assert_eq!(
        session.declare(0, 1, false, false, false, false).unwrap(),
        0
    );
    assert_eq!(session.begin(0, 0, 1).unwrap(), 1);
    assert!(session.put(0, 0, 0, 0, 0, true, &[0; 272]).unwrap());
    let snippet = ShaderSnippet::new::<AmbientOcclusion>("ao", "", AmbientOcclusion::FIELDS);
    let modes = [0, 0, 0, 1];
    let mut seed = 901u32;
    let mut refused = 0;
    let mut done = 0;
    let mut invalid = 0;
    let mut ids = [0; 2];
    let mut dst = vec![0; 70000];
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |e| {
        if !e.to_string().contains("effect `tone`") {
            original(e)
        }
    }));
    for i in 0..n {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        };
        let mut a: [u32; 16] = std::array::from_fn(|_| next());
        let b: [u32; 16] = std::array::from_fn(|_| next());
        let phase = if i < BITS.len() { BITS[i] } else { next() };
        if i < BITS.len() {
            a.fill(phase);
        }
        let to_slots = |v: &[u32; 16]| -> [[f32; 4]; 4] {
            std::array::from_fn(|j| std::array::from_fn(|l| f32::from_bits(v[j * 4 + l])))
        };
        let mut stock = snippet.pack::<8>(&to_slots(&a), &to_slots(&b));
        stock.resize(272, 0);
        let mut pkt = [0u8; 272];
        assert_eq!(k::gp_pack(&a, &b, &modes, &mut pkt).unwrap(), 0);
        assert_eq!(&pkt[..], stock, "pack {i} {a:?} {b:?}");
        let values = snippet.blend::<8>(&stock, f32::from_bits(phase));
        let mut out = [0; 16];
        assert!(k::gp_blend(phase, &[0, 0, 0, 1], &pkt, &mut out).unwrap());
        for (j, v) in values.iter().enumerate() {
            assert_eq!(
                std::array::from_fn::<_, 4, _>(|i| bits(f32::from_bits(out[4 * j + i]))),
                v.value.map(bits),
                "blend {i} phase {phase:x} {a:?} {b:?}"
            );
        }
        assert_eq!(session.change(0, 0, 0, 0, false, &mut pkt).unwrap(), 1);
        assert!(session.publish(0, 0, 0, &mut pkt, &mut ids).unwrap());
        stock[260] = 1;
        stock[264] = 1;
        assert_eq!(&pkt[..], stock, "transfer {i}");
        assert_eq!(session.settle(0, 0, 0, &mut pkt, &mut ids).unwrap(), 1);
        stock.copy_within(128..256, 0);
        assert_eq!(&pkt[..], stock, "settle {i}");
        // The original requires static text. Reuse a finite grammar corpus with
        // a fresh namespace for each combination, keeping memory bounded.
        let source = shader(i % 8192);
        let ns = format!("post_{i}_{}", next());
        let mut shadow = [0];
        let answer = std::panic::catch_unwind(|| source.assemble(&ns));
        let text = source.source();
        let len =
            k::rc_scope(text.as_bytes(), ns.as_bytes(), false, &mut shadow, &mut dst).unwrap();
        match answer {
            Ok(s) => assert!(
                len == s.len() as u64 && dst[..len as usize] == *s.as_bytes(),
                "scope {i} {ns} {text:?} got {len}, expected {s:?}"
            ),
            Err(e) => {
                let error = e.downcast_ref::<String>().unwrap();
                assert!(
                    len >> 63 != 0 && len != u64::MAX,
                    "refusal {i} {text:?} {error}"
                );
                if len == u64::MAX - 1 {
                    assert!(
                        error.contains("has no") && error.contains("fn effect"),
                        "{error}"
                    );
                } else {
                    let ident = &text[(shadow[0] >> 32) as usize..shadow[0] as u32 as usize];
                    assert!(
                        error.contains(&format!(
                            "declares {}",
                            format_args!("{q}{ident}{q}", q = char::from(96))
                        )),
                        "{error}"
                    );
                }
                refused += 1;
            }
        }
        let tag = (i % 256) as u8;
        let part = [tag, 0, 0x20];
        if std::str::from_utf8(&part).is_err() {
            assert_eq!(
                k::rc_scope(&part, b"", false, &mut shadow, &mut dst).unwrap(),
                u64::MAX
            );
            invalid += 1;
        }
        let depth = i % 2 == 1;
        let number = if i == 0 { u32::MAX } else { a[0] };
        let symbol = numbered("post_", number as usize, "_effect");
        let size = k::gp_baked_numbered(1, number, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..size], symbol.as_bytes(), "name {i}");
        let reference = if depth {
            shader_stage::<true>(number as usize, &symbol, false)
        } else {
            shader_stage::<false>(number as usize, &symbol, false)
        };
        let size =
            stage::gp_stage(number, symbol.as_bytes(), false, depth, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..size], reference.as_bytes(), "stage {i}");
        let split = (a[1] as usize) % 273;
        let input = vec![pkt[..split].to_vec(), pkt[split..].to_vec()];
        let bytes = frame_stream(input);
        let size =
            k::gp_frames(&[u32::try_from(split).unwrap(), 272 - u32::try_from(split).unwrap()], &pkt, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..size], bytes, "frames {i}");
        done += 1;
    }
    println!("{{\"seed\":901,\"pack\":{done},\"blend\":{done},\"publish\":{done},\"settle\":{done},\"scope\":{done},\"stage\":{done},\"framing\":{done},\"numbered\":{done},\"scope_refusals\":{refused},\"invalid_utf8\":{invalid},\"agx\":{agx},\"agx_platform_deltas\":{platform},\"agx_worst\":{worst}}}");
}
fn shader(i: usize) -> &'static ShaderSnippet {
    static SOURCES: std::sync::OnceLock<Vec<ShaderSnippet>> = std::sync::OnceLock::new();
    &SOURCES.get_or_init(|| {
        (0..8192)
            .map(|i| {
                ShaderSnippet::new::<ToneMap>(
                    "tone",
                    Box::leak(grammar(i).into_boxed_str()),
                    ToneMap::FIELDS,
                )
            })
            .collect()
    })[i]
}
