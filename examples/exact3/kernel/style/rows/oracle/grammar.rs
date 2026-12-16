include!("rows_reference.inc");
use laser_style as k;
fn compare(s: &str, id: StyleId, hits: &mut [u64; 7]) {
    let b = s.as_bytes();
    let expected = spans(s);
    let mut actual = Vec::new();
    let mut found = false;
    for slash in [false, true] {
        let mut state = [0u64; 5];
        let width = 1 + id.bit() as usize % 47;
        loop {
            let i = state[0] as usize;
            let end = b.len().min(i + width);
            match k::ks_rows_scan(&b[i..end], end == b.len(), slash, &mut state).unwrap() {
                0 => assert!(state[0] > i as u64),
                1 => {
                    assert!(!slash);
                    actual.push(state[3] | state[4] << 32)
                }
                2 => {
                    assert!(slash);
                    found = true;
                    break;
                }
                3 => break,
                _ => panic!("bad span {s:?} at {i}"),
            }
        }
    }
    assert_eq!(actual, expected, "spans {s:?}");
    let target = [
        flag(sides::elliptical(s)),
        edge(s),
        line(StyleValue::Text(s.into())),
        abs(s),
        auto(s),
        flag(StyleValue::text_unsets(s, id)),
    ];
    let text = style::metrics::text(s).unwrap_or(s);
    let result = [
        flag(found),
        k::ks_rows_edge(b).unwrap() as u64,
        k::ks_rows_line(1, 0., b).unwrap(),
        k::ks_rows_absolute(b).unwrap(),
        k::ks_rows_auto(b).unwrap(),
        flag(k::ks_rows_unsets(id.bit(), StyleMask::INHERITED.has(id), text.as_bytes()).unwrap()),
    ];
    assert_eq!(result, target, "{id:?} {s:?}");
    hits[0] += flag(!expected.is_empty());
    for i in 0..6 {
        hits[1 + i] += flag(target[i] != if (2..=4).contains(&i) { u64::MAX } else { 0 });
    }
}
fn masks() -> usize {
    let mut total = 0;
    let mut check = |mask: StyleMask| {
        let mut ids = [0; 256];
        let n = k::ks_rows_ids(&mask.words, &mut ids).unwrap() as usize;
        let v: Vec<_> = mask.iter().map(|id| id.bit() as u8).collect();
        assert_eq!(&ids[..n], v, "{mask:?}");
        total += 1;
    };
    check(StyleMask::EMPTY);
    check(StyleMask::ALL);
    check(StyleMask::RESERVED);
    for id in StyleId::ALL {
        check(StyleMask::of(id));
        check(StyleMask::ALL.minus(StyleMask::of(id)));
    }
    let mut state = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..4000 {
        let mut mask = StyleMask::EMPTY;
        for w in &mut mask.words {
            *w = next(&mut state)
        }
        check(mask);
    }
    total
}
fn main() {
    let mut state = 8749237;
    let mut hits = [0; 7];
    let mut count = 0;
    let mut invalid = 0;
    let mut one = |s: &str, id: StyleId| {
        compare(s, id, &mut hits);
        count += 1;
    };
    for byte in 0..=255 {
        let raw = [b'4', byte, b'p', b'x'];
        match std::str::from_utf8(&raw) {
            Ok(s) => one(s, StyleId::Width),
            Err(_) => invalid += 1,
        }
    }
    for n in [0, 1, 2, 65535, 65536, 262144] {
        for s in [
            "(".repeat(n) + "/" + &")".repeat(n),
            "0".repeat(n) + "3px",
            " ".repeat(n) + "AUTO\n",
            "4 ".repeat(n),
        ] {
            one(&s, StyleId::Height)
        }
    }
    let spaces = [
        "", " ", "\t", "\r\n", "\u{c}", "\u{85}", "\u{a0}", "\u{3000}", "\x0b", "\n\n",
    ];
    let units = [
        "px", "PX", "Px", "in", "cM", "mm", "pT", "pc", "%", "em", "", "", "pX\0",
    ];
    let numbers = [
        "",
        "0",
        "-0",
        "1.25",
        "3.4e38",
        "3.5e38",
        "-1e-900",
        "1e+03",
        "0.0",
        "-2",
        "2147483648",
        "-2147483648",
        "-2147483649",
        "+.5",
        "1.",
        "..1",
        "１２",
        "NaN",
        "-inf",
    ];
    let terms = [
        "",
        "unset",
        "INHERIT",
        "none",
        "NORMAL",
        "currentColor",
        "auto",
        "text",
        "ex",
        "cap",
        "text-alphabetic",
        "cap-alphabetic",
        "ex-alphabetic",
        "/",
        "(",
        ")",
        "light-dark(#fff, #000)",
        "-exact-body",
        "calc(20px / 2)",
        "\x00",
        "🙂",
    ];
    for i in 0..1_000_000 {
        let id = StyleId::ALL[next(&mut state) as usize % StyleId::ALL.len()];
        let mut choose = |a: &[&'static str]| a[next(&mut state) as usize % a.len()];
        let (l, r, u, n, t) = (
            choose(&spaces),
            choose(&spaces),
            choose(&units),
            choose(&numbers),
            choose(&terms),
        );
        let s = match i % 10 {
            0 => t.to_string(),
            1 => format!("{l}{t}{r}"),
            2 => format!("{n}{u}"),
            3 => format!("{l}{n}px{r}"),
            4 => format!("{l}{}{r}", i * 7),
            5 => format!("+{i}.{}e-2{u}", i % 97),
            6 => format!("calc({t}{l}({n}{u}) / 2){r}{u}"),
            7 => format!("{t}{l}/{r}{n}{u}"),
            8 => format!("{}{}{}", choose(&terms), t, choose(&terms)),
            _ => format!("{}{l}({n}{u}{r}/{t}{}", choose(&terms), choose(&terms)),
        };
        one(&s, id);
        let bits = next(&mut state) as u32;
        let x = f32::from_bits(bits);
        let mut out = String::new();
        css::number_into(&mut out, x);
        let mut buf = [0; 128];
        let len = k::ks_rows_css(32, bits, 0, 0, &mut buf).unwrap() as usize;
        assert_eq!(out.as_bytes(), &buf[..len], "{bits:x}");
        let n = f64::from_bits(next(&mut state));
        assert_eq!(
            line(StyleValue::Number(n)),
            k::ks_rows_line(0, n, &[]).unwrap(),
            "{n:?}"
        );
    }
    let mut results = hits.to_vec();
    results.push(projections(count));
    results.extend(scalar_grammar(&mut state,count));
    println!("{count} {invalid} {} {results:?}", masks());
}

fn projections(count: usize) -> u64 {
    let mut seed = 0x4c9b12e49d5388b1;
    let mut ok = 0;
    let mut s = StyleProps::default();
    for _ in 0..count {
        let bits = next(&mut seed);
        let mut scalar = |bit: u32| {
            if bits & (1u64 << bit) != 0u64 {
                f32::INFINITY
            } else {
                f32::from_bits(next(&mut seed) as u32)
            }
        };
        s.flex_grow = scalar(0);
        s.flex_shrink = scalar(1);
        s.opacity = scalar(2);
        s.translate = Vec2 {
            x: scalar(3),
            y: scalar(4),
        };
        s.mask = StyleMask::EMPTY;
        s.written = StyleMask::EMPTY;
        for (i, id) in [
            StyleId::FlexGrow,
            StyleId::FlexShrink,
            StyleId::Opacity,
            StyleId::Translate,
        ]
        .into_iter()
        .enumerate()
        {
            if bits & (256 << i) != 0 {
                s.mask.set(id)
            }
            if bits & (4096 << i) != 0 {
                s.written.set(id)
            }
        }
        let expected = s.check_finite();
        let mut ids = [0; 256];
        let n = k::ks_rows_ids(&s.mask.words, &mut ids).unwrap() as usize;
        let mut data = [0; 520];
        let mut table = k::ks_rows_snapshot(&ids[..n], &s.written.words, &mut data).unwrap();
        assert_eq!(table.count, n as u32);
        assert_eq!(&data[..4], &s.mask.words);
        for i in 0..4 {
            assert_eq!(data[4 + i], s.mask.words[i] & s.written.words[i])
        }
        let mut op =
            k::ks_rows_request(&mut table, &mut data, 256, Default::default(), false).unwrap();
        while op >= 512 {
            let id = op - 512;
            let (tag, raw) = match s.get(StyleId::from_bit(id).unwrap()) {
                style::RowValue::Number(v) => (29, v.to_bits()),
                style::RowValue::Vec2(v) => (31, f(v.x) | (f(v.y) << 32)),
                _ => unreachable!(),
            };
            let value = k::KsRowValue {
                tag,
                payload: id,
                bits: raw,
            };
            let valid =
                k::ks_rows_finite(k::ks_rows_action(tag).unwrap(), raw, raw >> 32, &[], false)
                    .unwrap();
            op = k::ks_rows_request(&mut table, &mut data, id, value, valid).unwrap();
        }
        assert_eq!(op, expected.map_or_else(|id| 256 + id.bit(), |_| 1));
        ok += flag(expected.is_ok());
    }
    ok
}

fn scalar_grammar(state:&mut u64,count:usize)->[u64;5]{
    let mut accepted=[0;5];
    let colors=["red","transparent","rgb(0,0,0)","rgb(1 2 3)","#ab3","#12345678","(","invalid",")","\0","é","",",","\t", "hsl(0 100% 50%)"];
    let sizes=["","-1px","0","2px","px","0.1px","1in","20%","12pt","12Q","-0mm","1vw","max-content"," min-content "," FIT-CONTENT ","1PX","1e-40cm","none","2rem","1.px","\u{a0}0px","\0","\n"];
    for i in 0..count {
        let (x,y)=(next(state),next(state));
        let a=colors[x as usize%colors.len()];
        let b=colors[y as usize%colors.len()];
        let s=match i%7{
            0=>format!("light-dark({a}, {b})"),
            1=>format!(" light-dark(#{:06x},{b}) ",x&0xffffff),
            2=>format!("{a}({a},{b}),{a}"),
            3=>format!("light-dark({a},rgb({},{},{}))",x&255,y&255,(x>>8)&255),
            4=>format!("{a}{b}"),
            5=>format!("light-dark({a}{b})"),
            _=>a.to_owned(),
        };
        let (comma,pair)=style::ks_rows_pair_info(&s);
        let pos=k::ks_rows_comma(s.as_bytes()).unwrap();
        assert_eq!(pos,comma.map_or(u32::MAX,|p|p as u32),"{i} {s:?}");
        let got=k::ks_rows_pair(s.as_bytes()).unwrap();
        let wanted=match pair{
            Some(ColorValue::LightDark(l,r))=>(1,l.0 as u64|(r.0 as u64)<<32),
            None=>(7,0),_=>unreachable!()
        };
        assert_eq!((got.tag,got.bits),wanted,"{i} {s:?}");
        let plain=Color::parse(&s).map_or(0,|c|1<<32|c.0 as u64);
        assert_eq!(k::ks_rows_color(1,0.,s.as_bytes()).unwrap(),plain,"{i} {s:?}");
        accepted[0]+=flag(comma.is_some());
        accepted[1]+=flag(pair.is_some());
        accepted[2]+=flag(plain!=0);
        let size=sizes[(y>>12) as usize%sizes.len()];
        let word=match i%5{
            0=>format!("{}.{:05}px",x%10000,y%100000),
            1=>format!("\t{}{}\n",x%1000,size),
            2=>format!("-{}e-{}px",x%1000,y%41),
            _=>size.to_string()
        };
        let v=k::KsStyleValue{tag:1,..Default::default()};
        let raw=StyleValue::Text(word.as_str().into());
        let shape=float(StyleId::ShapeMargin,raw.clone());
        assert_eq!(shape,k::ks_rows_float(94,&v,word.as_bytes()).unwrap(),"{i} {word:?}");
        accepted[3]+=flag(shape<(1<<32));
        let expected=length(StyleId::Left,raw,false);
        let value=k::ks_rows_length(StyleId::Left.bit(),&v,word.as_bytes(),false,2).unwrap();
        assert_eq!((value.tag as u64,value.aBits as u64,value.kind as u64),expected,"{i} {word:?}");
        accepted[4]+=flag(value.tag<10);
    }
    accepted
}
