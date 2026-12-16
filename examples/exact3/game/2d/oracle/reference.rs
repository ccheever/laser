include!("modules.rs");

fn blend(b: u32) -> Blend {
    [Blend::Opaque, Blend::Alpha, Blend::Add][b as usize]
}

fn random(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

fn row(label: &str, words: &[u32]) {
    print!("{label}");
    for word in words {
        print!(" {word}");
    }
    println!();
}

fn halves(x: u64) -> [u32; 2] {
    [x as u32, (x >> 32) as u32]
}

fn order_case(b: u32, l: i16, mode: u32, w: u32, next: u32) {
    let order = if mode == 0 {
        Order::Y
    } else {
        Order::Key(w as i32)
    };
    let packed = std::panic::catch_unwind(|| sort::pack(blend(b), l, order, f32::from_bits(w)));
    let key = packed.unwrap_or(u64::MAX);
    let decoded = match sort::decode_order(key) {
        Order::Y => 0,
        Order::Key(k) => (1u64 << 32) | k as u32 as u64,
    };
    let moved =
        std::panic::catch_unwind(|| sort::rekey_y(key, f32::from_bits(next))).unwrap_or(u64::MAX);
    let band = [sort::OPAQUE_KEYS, sort::ALPHA_KEYS, sort::ADD_KEYS][b as usize].clone();
    let mut words = vec![b, l as u16 as u32, mode, w, next];
    for x in [key, decoded, moved, band.start, band.end] {
        words.extend(halves(x));
    }
    row("sort", &words);
}

#[cfg(not(benchmark))]
fn main() {
    if let Ok(data) = std::fs::read_to_string("payloads") {
        return payload_fixtures(data);
    }
    if std::env::args().nth(1).as_deref()==Some("generated"){
        std::panic::set_hook(Box::new(|info| {
            if info.location().is_none_or(|p| !p.file().ends_with("refusal.rs")) {
                eprintln!("{info}");
            }
        }));
        return generated();
    }
    std::panic::set_hook(Box::new(|_| {}));
    for bits in 0u32..32 {
        let mut r=vec![bits>>4,(bits&7)|((bits&8)<<20)];
        let mut log=RegistrationLog(0);
        let quad=RegistrationInput(if bits&16!=0 {r[1]} else {0}).register(&mut log);
        r.push(log.0);
        r.extend(quad.chunks_exact(4).map(|c|u32::from_le_bytes(c.try_into().unwrap())));
        row("registration",&r);
    }
    text::inline_cases();
    particles::install_cases();
    particles::particle_shaders();
    layers::predicate_cases();
    examples();
    sprite_cases();
    projection_cases();
    for bits in [0x4c6ff4e0,0x4c6ff4df,0x4c6ff4e1,0xcc6ff4e0] {
        let mut bytes=f32::from_bits(bits).to_string().into_bytes();
        let mut w=vec![bits,u32::try_from(bytes.len()).unwrap()];
        bytes.extend([0;3]);
        w.extend(bytes.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
        row("roundtie",&w);
    }
    for [dx,ex,advance] in std::hint::black_box([[0.0f32,-0.0,0.0],[-0.0,0.0,0.0],[0.0,-0.0,-0.0],[-0.0,0.0,-0.0]]) {
        let glyphs=vec![Glyph::new('A',[0,0,1,1],advance,Vec2::new(dx,0.)),
                        Glyph::new('B',[0,0,1,1],advance,Vec2::new(ex,0.))];
        let mut w=Vec::new();
        for g in &glyphs {glyph_words(&mut w,g);}
        let id=GlyphSetId::new(7);
        let kerning=if advance.is_sign_negative(){vec![(('A','B'),advance)]}else{vec![]};
        let set=text::PreparedSet{id,line_height:1.,baseline:1.,replacement:0,glyphs,kerning};
        let l=text::layout(&Text::new("AB",1.,[255;4]).alignment(Alignment::Center).set(id),&[set]);
        w.extend(l.rect.map(f32::to_bits));
        w.extend(l.glyphs.iter().map(|g|g.at.x.to_bits()));
        row("zerotext",&w);
    }
    quad_cases();
    report::checks();
    generations();
    view_cases();
    wait_probe::cases();
    clip_cases();
    set_cases();
    let mut state = 705;
    physics(&mut state);
    records(&mut state);
    sync::cache_cases();
    pictures::page_assets();
    layers::checks();
    layers::layer_variants();
    let mut seed = 2031;
    encodings(&mut seed);
    fonts(&mut seed);
    hud::checks();
    hud::layout_checks();
    pending_cases();
    layouts();
    atlases();
    geometry_cases(&mut seed);
    for i in 0..2 {
        let (key, y) = fixture(i);
        order_case(0, 0, 0, y.to_bits(), 0);
        order_case(0, 0, 1, key as u32, y.to_bits());
    }
    for w in fixture_keys().into_iter().chain([
        0,
        1,
        0x80000000,
        0x80000001,
        0x7f7fffff,
        0xff7fffff,
        0x7f800000,
        0xff800000,
        0x7fc00001,
        u32::MAX,
    ]) {
        for mode in 0..2 {
            for layer in [i16::MIN, -1, 0, i16::MAX] {
                order_case(mode + 1, layer, mode, w, w);
            }
        }
    }
    for i in 0..128 {
        order_case(
            i % 3,
            random(&mut seed) as i16,
            i % 2,
            random(&mut seed),
            random(&mut seed),
        );
    }
}
#[cfg(benchmark)]
include!("bench.rs");

fn encodings(seed: &mut u32) {
    let mut quad: Vec<_> = QUAD.into_iter().flatten().map(f32::to_bits).collect();
    quad.push(PAYLOAD as u32);
    row("quad", &quad);
    for (i, (name, builder)) in Sprites::KINDS.iter().enumerate() {
        for (b, text) in [name, builder].into_iter().enumerate() {
            let mut v = vec![i as u32, b as u32];
            v.extend(text.bytes().map(u32::from));
            v.push(0);
            row("kind", &v);
        }
    }
    let mut edge_seed = *seed;
    for i in 0..49 {
        let seed = if i == 48 { &mut edge_seed } else { &mut *seed };
        let rect = if i == 48 {
            [1, 2, u32::MAX - 1, u32::MAX - 2]
        } else {
            [i, 7, 2, 4]
        };
        let dims = if i == 48 {
            [u32::MAX; 2]
        } else {
            [if i == 47 { u32::MAX } else { 51 }, 13]
        };
        let flip = [i & 1 != 0, i & 2 != 0];
        let mut words = rect.to_vec();
        words.extend(dims);
        words.push(i & 3);
        words.extend(uv(rect, dims, flip).map(f32::to_bits));
        let b = i % 3;
        let l = random(seed) as i16;
        let o = if i % 2 == 1 {
            Order::Y
        } else {
            Order::Key(i as i32)
        };
        let g = random(seed) as u8;
        words.extend([
            i,
            b,
            i % 2,
            g as u32,
            l as u16 as u32,
            pack_word1(i, blend(b), o, g, l),
        ]);
        let alpha = [0, 254, 255, 128][i as usize % 4];
        let rejected =
            std::panic::catch_unwind(|| opaque_alpha("Sprite tint", blend(b), alpha)).is_err();
        words.extend([alpha as u32, if rejected { 204 } else { 0 }]);
        let mut a: [u32; 12] = std::array::from_fn(|_| random(seed));
        a[1] = 0xffc12345;
        a[3] = 0x80000000;
        words.extend(a);
        let f = a.map(f32::from_bits);
        let data = encode_payload(
            f[..4].try_into().unwrap(),
            f[4..8].try_into().unwrap(),
            f[8..10].try_into().unwrap(),
            a[10],
            a[11],
        );
        words.extend(
            data.chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        row("encode", &words);
    }
}

fn fonts(seed: &mut u32) {
    let mut metrics = vec![
        GLYPH_SIZE[0],
        GLYPH_SIZE[1],
        FONT_ATLAS_SIZE[0],
        font::ASCII_ATLAS_SIZE[0],
        font::LINE_HEIGHT.to_bits(),
        font::BASELINE.to_bits(),
        font::ascii_set().replacement as u32,
    ];
    for i in 0..=14 {
        metrics.push(font::glyph_char(i).map_or(0, |c| c as u32));
    }
    row("metrics", &metrics);
    for code in (30..=128).chain([0, 233, 0x1f680, 0x10ffff]) {
        let ch = char::from_u32(code).unwrap();
        let mut words = vec![code];
        for bitmap in [
            exact_game_2d::builtin_glyph_bitmap(ch),
            exact_game_2d::glyph_bitmap(ch),
        ] {
            words.extend(halves(bitmap.map_or(u64::MAX, |a| {
                a.into_iter().rev().fold(0, |n, b| (n << 8) | b as u64)
            })));
        }
        if let Some(g) = exact_game_2d::builtin_glyph(ch) {
            words.push(code);
            words.extend(g.cell);
            words.extend([
                g.advance.to_bits(),
                g.offset.x.to_bits(),
                g.offset.y.to_bits(),
            ]);
        }
        row("bitmap", &words);
    }
    for (i, bytes) in [font::ascii_atlas_rgba(), font::font_atlas_rgba()]
        .into_iter()
        .enumerate()
    {
        let mut words = vec![i as u32];
        words.extend(
            bytes
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        row("raster", &words);
    }
    for i in 0..14 {
        formatted(sample(i).1, false);
    }
    for value in [0, -1, 59, 60, 61, i64::MIN, i64::MAX] {
        for flags in 0..8 {
            formatted(
                Number::new(value, 8., [255; 4])
                    .zero_pad(flags & 1 != 0)
                    .percent(flags & 2 != 0)
                    .minutes_seconds(flags & 4 != 0)
                    .digits(7)
                    .decimals(flags % 3),
                false,
            );
        }
    }
    for ignore in [false, true] {
        formatted(
            Number::new(-1, 8., [255; 4])
                .digits(255)
                .zero_pad(true)
                .percent(true)
                .minutes_seconds(true)
                .decimals(255),
            ignore,
        );
    }
    for _ in 0..12 {
        let mut f = || (random(seed) as i32 as f32) / 33554432.;
        let (scale, base, x, y, dx, dy) = (f(), f(), f(), f(), f(), f());
        let glyph = Glyph::new('A', [0, 1, 5, 7], 6., Vec2::new(dx, dy));
        let at = font::place_glyph(scale, base, Vec2::new(x, y), &glyph);
        row(
            "place",
            &[scale, base, x, y, dx, dy, at.x, at.y].map(f32::to_bits),
        );
    }
}

fn formatted(n: Number, ignore: bool) {
    let mut v = halves(n.value as u64).to_vec();
    v.extend([
        n.digits as u32,
        n.decimals as u32,
        n.zero_pad as u32,
        n.percent as u32,
        n.minutes_seconds as u32,
        ignore as u32,
    ]);
    for (g, col) in font::format_number(&n, ignore) {
        assert_eq!(col as usize, v.len() - 8);
        v.push(g as u32 | (col << 8));
    }
    row("format", &v);
}

fn glyph_words(v: &mut Vec<u32>, g: &Glyph) {
    v.push(g.character as u32);
    v.extend(g.cell);
    v.extend([
        g.advance.to_bits(),
        g.offset.x.to_bits(),
        g.offset.y.to_bits(),
    ]);
}

fn layouts() {
    let prepared = text::prepare(&[font::ascii_set(), custom_set()]);
    let mut changed = custom_set();
    changed.glyphs[1].offset.y = 2.0;
    changed.kerning.insert(0, (('A', 'A'), 1.5));
    let extra = text::prepare(&[font::ascii_set(), changed]);
    for (idx, set) in prepared
        .sets
        .iter()
        .chain(extra.sets.iter().skip(1))
        .enumerate()
    {
        let sets = if idx == 2 {
            &extra.sets
        } else {
            &prepared.sets
        };
        for align in [Alignment::Start, Alignment::Center, Alignment::End] {
            for input in [
                "",
                "\n",
                "A\nBC\nD",
                "AV\nA?~",
                "Aλ🚀V\n",
                "0123456789ABCDEF",
                "AVAVA",
                "AAV",
                " AV\n\nV",
            ] {
                let value = Text::new(input, 7.25, [255; 4])
                    .alignment(align)
                    .line_gap(1.5)
                    .set(set.id);
                let layout = text::layout(&value, sets);
                let mut words = vec![idx as u32, align as u32, input.len() as u32];
                words.extend(layout.rect.map(f32::to_bits));
                words.extend([
                    layout.lines as u32,
                    layout.characters as u32,
                    layout.replaced as u32,
                ]);
                for g in &layout.glyphs {
                    words.push(g.part);
                    glyph_words(&mut words, &g.glyph);
                    words.extend([g.at.x.to_bits(), g.at.y.to_bits(), g.replacement as u32]);
                }
                let mut bytes = input.as_bytes().to_vec();
                while bytes.len() % 4 != 0 {
                    bytes.push(0);
                }
                words.extend(
                    bytes
                        .chunks_exact(4)
                        .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
                );
                row("layout", &words);
            }
        }
    }
    row("digest", &halves(exact_game_2d::text_layout_digest()));
}

fn shape_case(kind: ShapeKind) {
    let (tag, args) = match kind {
        ShapeKind::Circle { radius: r } => (KIND_CIRCLE, [r, 0., 0., 0.]),
        ShapeKind::Ring {
            radius: r,
            width: w,
        } => (KIND_RING, [r, w, 0., 0.]),
        ShapeKind::Arc {
            radius: r,
            width: w,
            from,
            to,
        } => (KIND_ARC, [r, w, from, to]),
        ShapeKind::Box { half, corner } => (KIND_BOX, [half.x, half.y, corner, 0.]),
        ShapeKind::Line { to, width } => (KIND_LINE, [to.x, to.y, width, 0.]),
        ShapeKind::Capsule { to, radius } => (KIND_CAPSULE, [to.x, to.y, radius, 0.]),
    };
    let mut v = vec![tag];
    v.extend(args.map(f32::to_bits));
    match std::panic::catch_unwind(|| shapes::geometry(kind)) {
        Ok((id, bbox, params)) => {
            assert_eq!(id, tag);
            v.push(0);
            v.extend(bbox.map(f32::to_bits));
            v.extend(params.map(f32::to_bits));
        }
        Err(_) => v.push(203 + tag),
    }
    row("shape", &v);
}
fn geometry_cases(seed: &mut u32) {
    for kind in fields_fixture() {
        shape_case(kind);
    }
    for n in [0., -1., 1., f32::from_bits(1), f32::INFINITY, f32::NAN] {
        shape_case(ShapeKind::Circle { radius: n });
        shape_case(ShapeKind::Ring {
            radius: 1.,
            width: n,
        });
        shape_case(ShapeKind::Arc {
            radius: 1.,
            width: 2.,
            from: n,
            to: 1.,
        });
        shape_case(ShapeKind::Arc {
            radius: 1.,
            width: 2.,
            from: 0.,
            to: n,
        });
        shape_case(ShapeKind::Box {
            half: Vec2::new(2., 1.),
            corner: n,
        });
        shape_case(ShapeKind::Line {
            to: Vec2::new(n, -n),
            width: 1.,
        });
        shape_case(ShapeKind::Capsule {
            to: Vec2::ZERO,
            radius: n,
        });
    }
    shape_case(ShapeKind::Box {
        half: Vec2::ONE,
        corner: 2.,
    });
    shape_case(ShapeKind::Line {
        to: Vec2::ONE,
        width: 0.,
    });
    for _ in 0..32 {
        let mut f = || (random(seed) as i32 as f32) / 65536.;
        let to = Vec2::new(f(), f());
        shape_case(ShapeKind::Line {
            to,
            width: f().abs(),
        });
        shape_case(ShapeKind::Capsule {
            to,
            radius: f().abs(),
        });
    }
}

fn atlases() {
    fn reason(err: Box<dyn std::any::Any + Send>) -> String {
        err.downcast_ref::<String>().cloned().unwrap_or_else(||err.downcast_ref::<&str>().unwrap().to_string())
    }
    for (cell, columns) in [(0,0),(1,0),(0,1),(1,1),(2,1),(2,u32::MAX)] {
        let result=std::panic::catch_unwind(|| Atlas::flat(cell,columns,&[[1;4];2]));
        let code=match result {
            Ok(_) => 0,
            Err(err) => {
                let msg=reason(err);
                if msg.contains("divide by zero") {1}
                else if msg.contains("multiply with overflow") {2}
                else {assert!(msg.contains("pass four bytes a pixel"),"{msg}");200}
            }
        };
        row("flatplan",&[cell,columns,code]);
    }
    let a=Atlas::new([2,2],[2,2],(0..16).collect());
    for i in [0,1,2,3,4,5,0x3fffffff,0x40000000,u32::MAX] {
        let code=match std::panic::catch_unwind(||a.colour(i)) {
            Ok(colour) => u64::from(u32::from_le_bytes(colour)),
            Err(err) => {
                let msg=reason(err);
                if msg.contains("multiply with overflow") {u64::MAX}
                else if let Some(s)=msg.strip_prefix("range start index ") {
                    (2u64<<32)+s.split_whitespace().next().unwrap().parse::<u64>().unwrap()
                } else {
                    let end=msg.strip_prefix("range end index ").unwrap().split_whitespace().next().unwrap();
                    (1u64<<32)+end.parse::<u64>().unwrap()
                }
            }
        };
        let [lo,hi]=halves(code);
        row("colour",&[i,lo,hi]);
    }
    for [w, h, c, r, n] in [
        [0x7fffffff, 0x80000001, 0, 0, 0],
        [0x80000000, 0x80000000, 0, 0, 0],
        [u32::MAX, u32::MAX, 1, 1, 0],
        [64, 64, 4, 4, 12288],
        [64, 64, 5, 4, 16384],
        [0, 1, 1, 1, 0],
        [0, 0, 0, 0, 0],
        [2, 3, 0, 0, 23],
        [1, 1, 0, 1, 4],
        [1, 1, 1, 0, 4],
        [2, 3, 1, 2, 24],
        [2, 3, 2, 3, 24],
        [2, 3, 2, 3, 25],
    ] {
        let result = std::panic::catch_unwind(|| {
            exact_game_2d::Atlas::new([w, h], [c, r], vec![0; n as usize])
        });
        let code = if let Err(e) = result {
            let msg = reason(e);
            if msg.contains("multiply with overflow") {
                2
            } else if msg.contains("grid") {
                201
            } else {
                assert!(msg.contains("pass four bytes a pixel"), "{msg}");
                200
            }
        } else {
            0
        };
        row("admit", &[w, h, c, r, n, code]);
    }
    for n in 0..=6 {
        let colours: Vec<_> = (0..n).map(|i| [i, 1, 2, 255]).collect();
        let atlas = Atlas::flat(2, 3, &colours);
        let mut v = vec![n as u32, atlas.size[0], atlas.size[1], atlas.cells()];
        v.extend(colours.iter().copied().map(u32::from_le_bytes));
        v.extend(
            atlas
                .rgba
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        row("flat", &v);
    }
    let atlas = Atlas::new([7, 5], [7, 5], (0..140).collect());
    for (kind, cell, [x, y, w, h]) in [
        (0, 0, [0; 4]),
        (0, 34, [0; 4]),
        (0, 35, [0; 4]),
        (1, 0, [6, 0, 4, 4]),
        (1, 0, [2, 1, 5, 4]),
        (1, 0, [0, 0, 0, 1]),
        (1, 0, [5, 4, 1, 0]),
        (1, 0, [2, 1, u32::MAX, 4]),
        (1, 0, [0, 4, 1, 2]),
    ] {
        let region = if kind == 0 {
            Region::Cell(cell)
        } else {
            Region::Rect {
                x,
                y,
                width: w,
                height: h,
            }
        };
        for flip in 0..4 {
            let mut v = vec![kind, cell as u32, x, y, w, h, flip];
            match std::panic::catch_unwind(|| {
                atlas.region_uv_and_colour(region, [flip & 1 != 0, flip & 2 != 0])
            }) {
                Ok((uv, colour)) => {
                    v.push(0);
                    v.extend(uv.map(f32::to_bits));
                    v.push(u32::from_le_bytes(colour));
                }
                Err(_) => v.push(202 + kind),
            }
            row("region", &v);
        }
    }
}

fn pending_cases() {
    use exact_game_fx::{Frame, Picture};
    let pending = pictures::pending_particle();
    let words: Vec<_> = pending
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    row("placeholder", &words);
    for count in pending_counts() {
        for seed in [false, true] {
            let mut held: Vec<_> = (0..count)
                .map(|i| {
                    (
                        i,
                        Frame::Picture {
                            picture: Picture(42),
                            frame: 0,
                        },
                    )
                })
                .collect();
            let mut bytes = vec![[0; 48]; count * 64];
            let mut writes = 0;
            let mut words = vec![count as u32, seed as u32];
            let mut stale = vec![];
            for round in 0..10 {
                if round == 1 {
                    stale = held.clone();
                }
                if round == 2 && seed {
                    held = stale.clone();
                }
                let mut visits = 0;
                pictures::resolve_pending(
                    &mut held,
                    &mut bytes,
                    |_| {
                        visits += 1;
                        (round > 0).then_some([7; 48])
                    },
                    |_, _| writes += 1,
                );
                words.extend([visits, writes, held.len() as u32]);
                assert!(bytes[count..].iter().flatten().all(|&v| v == 0));
                for payload in &bytes[..count] {
                    assert!(payload.iter().all(|&v| v == payload[0]));
                    words.push(payload[0] as u32);
                }
            }
            row("pending", &words);
        }
    }
}

fn payload_fixtures(file: String) {
    for line in file.lines() {
        let mut v: Vec<u32> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let f = |i: usize| f32::from_bits(v[i]);
        let bytes = encode_payload(
            [f(0), f(1), f(2), f(3)],
            [f(4), f(5), f(6), f(7)],
            [f(8), f(9)],
            v[10],
            v[11],
        );
        v.extend(
            bytes
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        row("captured", &v);
    }
}

fn examples() {
    let mut w = halves(text_layout_hash()).to_vec();
    let mut string = line().into_bytes();
    string.extend([10, 0]);
    w.extend(
        string
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
    );
    row("example", &w);
    for n in [0, 1, 7, 48, 255, 256, 259] {
        for encode in [packet0, packet1, packet2] {
            let mut input: Vec<_> = (0..n).map(|i| i as u8).collect();
            let answer = encode(input.clone());
            input.extend(answer);
            input.extend([0; 3]);
            let mut w = vec![n];
            w.extend(
                input
                    .chunks_exact(4)
                    .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
            );
            row("packet", &w);
        }
    }
}

fn sprite_cases() {
    use exact_game_render_core::Filter;
    let size = Vec2::new(-0.0, 7.5);
    let base = Sprite::cell(0, size);
    assert_eq!(base.order, Order::default());
    assert_eq!(base.blend, Blend::default());
    let handle = Picture(0xaffeffff_13572468);
    for sprite in [
        Sprite::cell(0xffff, size),
        Sprite::rect(13, 17, 19, 21, size),
        Sprite::in_layer(Filter::Linear, 55, [23, 27, 29, 31], size),
        Sprite::of(handle),
    ] {
        let words = |s: &Sprite| {
            let mut v = match s.region {
                Region::Cell(i) => [0, i.into(), 0, 0, 0, 0, 0],
                Region::Rect {
                    x,
                    y,
                    width,
                    height,
                } => [1, x, y, width, height, 0, 0],
                Region::Layer {
                    filter,
                    layer,
                    rect: [a, b, c, d],
                } => [2, (filter == Filter::Linear) as u32, layer, a, b, c, d],
                Region::Picture {
                    picture: Picture(p),
                    frame,
                } => [3, p as u32, (p >> 32) as u32, frame, 0, 0, 0],
            }
            .to_vec();
            let (kind, key) = match s.order {
                Order::Key(i) => (1, i as u32),
                Order::Y => (0, 0),
            };
            v.extend([
                s.size.x.to_bits(),
                s.size.y.to_bits(),
                u32::from_le_bytes(s.tint),
                s.layer as u32,
                kind,
                key,
                s.blend as u32,
                s.pivot.x.to_bits(),
                s.pivot.y.to_bits(),
                s.flip[0] as u32,
                s.flip[1] as u32,
            ]);
            v
        };
        let mut v = words(&sprite);
        let framed = sprite.frame(0xabcdefff);
        v.extend(words(&framed));
        let edited = framed
            .size(Vec2::new(1.0, -0.0))
            .tint([1, 2, 3, 4])
            .layer(-2048)
            .order(Order::Key(-8))
            .blend(Blend::Add)
            .pivot(Vec2::new(7.5, 1.0))
            .flip([false, true]);
        v.extend(words(&edited));
        v.extend(words(&edited.region(Region::Cell(1)).order(Order::Y)));
        row("sprite", &v);
    }
}
